use std::{
    ffi::{c_int, c_uchar, c_uint, c_void},
    io::{Read, Seek, SeekFrom},
};

use anyhow::{Result, bail};

pub use selixyyap_model::chat::fit;
use selixyyap_model::chat::{Animation, AnimationReader, Picture, Pixels};

#[repr(C)]
struct Raw {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Default)]
struct Info {
    width: c_int,
    height: c_int,
    duration_ms: i64,
    sample_rate: c_int,
    channels: c_int,
}

type ReadFn = unsafe extern "C" fn(*mut c_void, *mut u8, c_int) -> c_int;
type SeekFn = unsafe extern "C" fn(*mut c_void, i64, c_int) -> i64;

unsafe extern "C" {
    fn selixyyap_video_open(
        source: *mut c_void,
        read: ReadFn,
        seek: SeekFn,
        threads: c_uint,
        sound: c_int,
        info: *mut Info,
    ) -> *mut Raw;
    fn selixyyap_video_next(video: *mut Raw, time_ms: *mut i64, pictures: c_int) -> c_int;
    fn selixyyap_video_picture(
        video: *mut Raw,
        rgba: *mut c_uchar,
        width: c_int,
        height: c_int,
    ) -> c_int;
    fn selixyyap_video_sound(
        video: *const Raw,
        frames: *mut c_int,
        rate: *mut c_int,
        channels: *mut c_int,
    ) -> *const f32;
    fn selixyyap_video_seek(video: *mut Raw, time_ms: i64) -> c_int;
    fn selixyyap_video_free(video: *mut Raw);
}

const SEEK_SIZE: c_int = 0x10000;

const SOUND_ONLY: c_int = 2;

const ANIMATION_MS: u64 = 60_000;
pub(crate) const ANIMATION_FRAMES: usize = 3600;

pub fn is_video(data: &[u8]) -> bool {
    data.get(4..8) == Some(b"ftyp") || data.starts_with(&[0x1a, 0x45, 0xdf, 0xa3])
}

pub trait Source: Read + Seek + Send {
    fn size(&mut self) -> Option<u64>;
}

impl<T: AsRef<[u8]> + Send> Source for std::io::Cursor<T> {
    fn size(&mut self) -> Option<u64> {
        Some(self.get_ref().as_ref().len() as u64)
    }
}

impl Source for AnimationReader {
    fn size(&mut self) -> Option<u64> {
        match self {
            Self::Memory(reader) => reader.size(),
            Self::Disk(reader) => reader.get_ref().metadata().ok().map(|kept| kept.len()),
            Self::Kept(reader) => reader.get_ref().length(),
        }
    }
}

unsafe extern "C" fn read_source(source: *mut c_void, buffer: *mut u8, size: c_int) -> c_int {
    let (source, buffer) = unsafe {
        (
            &mut *source.cast::<Box<dyn Source + '_>>(),
            std::slice::from_raw_parts_mut(buffer, size.max(0) as usize),
        )
    };
    match source.read(buffer) {
        Ok(read) => read as c_int,
        Err(error) => {
            tracing::debug!(%error, "stopped reading a video");
            -1
        }
    }
}

unsafe extern "C" fn seek_source(source: *mut c_void, offset: i64, whence: c_int) -> i64 {
    let source = unsafe { &mut *source.cast::<Box<dyn Source + '_>>() };
    let to = match whence {
        SEEK_SIZE => return source.size().map_or(-1, |size| size as i64),
        0 => SeekFrom::Start(offset.max(0) as u64),
        1 => SeekFrom::Current(offset),
        2 => match source.size() {
            Some(size) => SeekFrom::Start((size as i64 + offset).max(0) as u64),
            None => return -1,
        },
        _ => return -1,
    };
    source.seek(to).map_or(-1, |at| at as i64)
}

pub struct Sound<'a> {
    pub rate: u32,
    pub channels: usize,
    pub samples: &'a [f32],
}

#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    Picture(Option<u64>),
    Sound(Option<u64>),
    End,
}

pub struct Video<'a> {
    raw: *mut Raw,
    _source: Box<Box<dyn Source + 'a>>,
    pub width: u32,
    pub height: u32,
    pub duration_ms: Option<u64>,
    pub sound: Option<(u32, usize)>,
}

unsafe impl Send for Video<'_> {}

impl<'a> Video<'a> {
    pub fn open(source: impl Source + 'a, sound: bool) -> Option<Self> {
        let threads = std::thread::available_parallelism().map_or(1, |cores| cores.get().min(4));
        Self::open_with(source, sound, threads)
    }

    pub fn open_sound(source: impl Source + 'a) -> Option<Self> {
        Self::open_as(source, SOUND_ONLY, 1)
    }

    fn open_with(source: impl Source + 'a, sound: bool, threads: usize) -> Option<Self> {
        Self::open_as(source, c_int::from(sound), threads)
    }

    fn open_as(source: impl Source + 'a, sound: c_int, threads: usize) -> Option<Self> {
        let mut source: Box<Box<dyn Source + 'a>> = Box::new(Box::new(source));
        let mut info = Info::default();
        let raw = unsafe {
            selixyyap_video_open(
                (&mut *source as *mut Box<dyn Source + 'a>).cast(),
                read_source,
                seek_source,
                threads as c_uint,
                sound,
                &mut info,
            )
        };
        if raw.is_null() {
            return None;
        }
        Some(Self {
            raw,
            _source: source,
            width: info.width as u32,
            height: info.height as u32,
            duration_ms: u64::try_from(info.duration_ms).ok(),
            sound: (info.sample_rate > 0 && info.channels > 0)
                .then_some((info.sample_rate as u32, info.channels as usize)),
        })
    }

    pub fn decode(&mut self) -> Result<Next> {
        self.next(true).map(|next| next.expect("pictures come"))
    }

    pub fn decode_sound(&mut self) -> Result<Option<Option<u64>>> {
        Ok(self.next(false)?.map(|next| match next {
            Next::Sound(time) => time,
            _ => unreachable!("only sound comes"),
        }))
    }

    fn next(&mut self, pictures: bool) -> Result<Option<Next>> {
        let mut time_ms = -1;
        let got = unsafe { selixyyap_video_next(self.raw, &mut time_ms, c_int::from(pictures)) };
        let time = u64::try_from(time_ms).ok();
        match got {
            1 => Ok(Some(Next::Picture(time))),
            2 => Ok(Some(Next::Sound(time))),
            0 => Ok(Some(Next::End)),
            3 => Ok(None),
            -2 => bail!("the video's pictures are in a format SelixyYap doesn't show"),
            _ => bail!("could not decode the video ({got})"),
        }
    }

    pub fn picture(&mut self, rgba: &mut [u8], width: u32, height: u32) -> Result<()> {
        if rgba.len() < width as usize * height as usize * 4 || width == 0 || height == 0 {
            bail!(
                "a {width}×{height} picture doesn't fit {} bytes",
                rgba.len()
            );
        }
        let done = unsafe {
            selixyyap_video_picture(self.raw, rgba.as_mut_ptr(), width as c_int, height as c_int)
        };
        if done < 0 {
            bail!("could not convert the video's picture");
        }
        Ok(())
    }

    pub fn sound(&self) -> Sound<'_> {
        let (mut frames, mut rate, mut channels) = (0, 0, 0);
        unsafe {
            let samples = selixyyap_video_sound(self.raw, &mut frames, &mut rate, &mut channels);
            if samples.is_null() || frames <= 0 || rate <= 0 || channels <= 0 {
                return Sound {
                    rate: 0,
                    channels: 0,
                    samples: &[],
                };
            }
            Sound {
                rate: rate as u32,
                channels: channels as usize,
                samples: std::slice::from_raw_parts(samples, frames as usize * channels as usize),
            }
        }
    }

    pub fn seek(&mut self, time_ms: u64) -> Result<()> {
        if unsafe { selixyyap_video_seek(self.raw, time_ms as i64) } < 0 {
            bail!("could not move to {time_ms} ms in the video");
        }
        Ok(())
    }
}

impl Drop for Video<'_> {
    fn drop(&mut self) {
        unsafe { selixyyap_video_free(self.raw) };
    }
}

pub struct Shown {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub delays: Vec<u32>,
}

impl Shown {
    pub fn picture(self, data: &[u8], kept: Option<&std::path::Path>) -> Picture {
        let animation = (self.delays.len() > 1).then(|| Animation::video(data, kept, self.delays));
        Picture {
            width: self.width,
            height: self.height,
            rgba: Pixels::new(self.width, self.height, self.rgba),
            animation,
        }
    }
}

pub fn decode_animation(data: &[u8], width: u32, height: u32) -> Option<Picture> {
    first_picture(data, width, height).map(|shown| shown.picture(data, None))
}

pub fn first_picture(data: &[u8], width: u32, height: u32) -> Option<Shown> {
    let mut video = Video::open(std::io::Cursor::new(data), false)?;
    let (width, height) = fit(video.width, video.height, width, height);
    let mut first = None;
    let mut delays = Vec::new();
    let (mut start, mut delay) = (None::<u64>, 100);
    let mut ended = false;
    loop {
        let time = match video.decode() {
            Ok(Next::Picture(time)) => time,
            Ok(Next::Sound(_)) => continue,
            Ok(Next::End) => {
                ended = true;
                break;
            }
            Err(error) => {
                tracing::debug!(%error, "could not decode a video's picture");
                break;
            }
        };
        if first.is_none() {
            let mut rgba = vec![0; width as usize * height as usize * 4];
            video.picture(&mut rgba, width, height).ok()?;
            first = Some(rgba);
        }
        let shows = match start {
            None => time.unwrap_or(0),
            Some(before) => {
                let time = time.unwrap_or(before + u64::from(delay));
                if time > before {
                    delay = (time - before).min(10_000) as u32;
                }
                delays.push(delay);
                time.max(before)
            }
        };
        start = Some(shows);
        if shows >= ANIMATION_MS || delays.len() >= ANIMATION_FRAMES {
            break;
        }
    }
    let last = start?;
    delays.push(match video.duration_ms {
        Some(end) if ended && end > last => (end - last).min(10_000) as u32,
        _ => delay,
    });
    Some(Shown {
        width,
        height,
        rgba: first?,
        delays,
    })
}

pub fn frames(
    file: impl Source + 'static,
    width: u32,
    height: u32,
) -> Box<dyn Iterator<Item = Vec<u8>>> {
    let Some(mut video) = Video::open_with(file, false, 1) else {
        return Box::new(std::iter::empty());
    };
    Box::new(std::iter::from_fn(move || {
        loop {
            match video.decode().ok()? {
                Next::Picture(_) => {
                    let mut rgba = vec![0; width as usize * height as usize * 4];
                    video.picture(&mut rgba, width, height).ok()?;
                    return Some(rgba);
                }
                Next::Sound(_) => {}
                Next::End => return None,
            }
        }
    }).take(ANIMATION_FRAMES))
}

pub fn decode_sound(data: &[u8], longest_seconds: usize) -> Result<Vec<i16>> {
    use anyhow::Context;
    let mut file = Video::open_sound(std::io::Cursor::new(data))
        .context("not a sound SelixyYap can play")?;
    let (rate, channels) = file.sound.context("the file has no sound")?;
    let mut resampler = crate::video_player::Resampler::new(rate, channels);
    let longest = longest_seconds * crate::audio_io::RATE as usize * 2;
    let mut samples = Vec::new();
    while samples.len() < longest && file.decode_sound()?.is_some() {
        let sound = file.sound();
        resampler.follow(sound.rate, sound.channels);
        samples.extend(
            resampler
                .run(sound.samples)
                .into_iter()
                .map(|sample| (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16),
        );
    }
    if samples.is_empty() {
        bail!("the sound is empty");
    }
    samples.truncate(longest);
    samples.shrink_to_fit();
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../testing/fixtures")
                .join(name),
        )
        .unwrap()
    }

    #[test]
    fn recognises_video_files() {
        assert!(is_video(b"\0\0\0\x20ftypisom"));
        assert!(is_video(&[0x1a, 0x45, 0xdf, 0xa3, 1]));
        assert!(!is_video(b"GIF89a"));
        assert!(!is_video(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn fits_without_enlarging() {
        assert_eq!(fit(498, 280, 360, 270), (360, 202));
        assert_eq!(fit(100, 50, 360, 270), (100, 50));
    }

    #[test]
    fn decodes_videos_into_animations() {
        for name in [
            "gif-h264.mp4",
            "gif-vp9.webm",
            "gif-av1.mp4",
            "gif-animated.avif",
        ] {
            let data = fixture(name);
            let picture =
                selixyyap_model::chat::decode_picture(&data, 32, 32).unwrap_or_else(|| panic!("{name}"));
            assert_eq!((picture.width, picture.height), (32, 18), "{name}");
            assert_eq!(
                picture.animation.as_ref().unwrap().delays,
                [100; 10],
                "{name}"
            );
            let frames: Vec<_> = picture.frames().collect();
            assert_eq!(frames.len(), 10, "{name}");
            assert_eq!(frames[0], *picture.rgba, "{name}");
            assert_ne!(frames[0], frames[5], "{name}");
            assert!(picture.rgba.chunks_exact(4).all(|pixel| pixel[3] == 255));
        }
        assert!(decode_animation(b"\0\0\0\x20ftypisom not really", 32, 32).is_none());
    }

    #[test]
    fn keeps_a_webms_transparency() {
        let data = fixture("gif-vp9-alpha.webm");
        let picture = selixyyap_model::chat::decode_picture(&data, 32, 18).unwrap();
        for frame in picture.frames() {
            let alpha = |x: usize, y: usize| frame[(y * 32 + x) * 4 + 3];
            assert!(alpha(4, 9) < 8, "left {}", alpha(4, 9));
            assert!(alpha(28, 9) > 247, "right {}", alpha(28, 9));
        }
    }

    #[test]
    fn shows_deeper_and_less_subsampled_pictures() {
        let frames = |name: &str| -> Vec<Vec<u8>> {
            let data = fixture(name);
            let picture =
                selixyyap_model::chat::decode_picture(&data, 32, 32).unwrap_or_else(|| panic!("{name}"));
            assert_eq!((picture.width, picture.height), (32, 18), "{name}");
            picture.frames().collect()
        };
        let first = |name: &str| -> Vec<u8> {
            let data = fixture(name);
            let mut video = Video::open(std::io::Cursor::new(&data[..]), false).unwrap();
            assert!(
                matches!(video.decode().unwrap(), Next::Picture(_)),
                "{name}"
            );
            let mut rgba = vec![0; 64 * 36 * 4];
            video.picture(&mut rgba, 64, 36).unwrap();
            rgba
        };
        let mean_difference = |a: &[u8], b: &[u8]| -> f64 {
            let sum: u64 = a
                .iter()
                .zip(b)
                .map(|(a, b)| u64::from(a.abs_diff(*b)))
                .sum();
            sum as f64 / a.len() as f64
        };
        for (name, like, within) in [
            ("gif-av1-10bit.mp4", "gif-h264.mp4", 3.0),
            ("gif-av1-12bit.mp4", "gif-h264.mp4", 3.0),
            ("gif-vp9-10bit.webm", "gif-h264.mp4", 3.0),
            ("gif-h264-10bit.mp4", "gif-h264.mp4", 3.0),
            ("gif-h264-422.mp4", "gif-h264.mp4", 8.0),
            ("gif-h264-444.mp4", "gif-h264.mp4", 12.0),
            ("gif-vp9-422.webm", "gif-h264-422.mp4", 3.0),
            ("gif-av1-422-10bit.mp4", "gif-h264-422.mp4", 3.0),
            ("gif-vp9-444-10bit.webm", "gif-h264-444.mp4", 3.0),
            ("gif-av1-444.mp4", "gif-h264-444.mp4", 3.0),
        ] {
            let (pictures, expected) = (frames(name), frames(like));
            assert_eq!(pictures.len(), expected.len(), "{name}");
            for (picture, expected) in pictures.iter().zip(&expected) {
                let mean = mean_difference(picture, expected);
                assert!(mean < within, "{name}: off by {mean} a channel");
            }
            let mean = mean_difference(&first(name), &first(like));
            assert!(
                mean < within,
                "{name} at its own size: off by {mean} a channel"
            );
        }
    }

    fn timeline(video: &mut Video<'_>) -> (Vec<u64>, Vec<u64>, usize) {
        let (mut pictures, mut sounds, mut samples) = (vec![], vec![], 0);
        let channels = video.sound.map_or(1, |(_, channels)| channels);
        loop {
            match video.decode().unwrap() {
                Next::Picture(time) => {
                    let mut rgba = vec![0; 16 * 9 * 4];
                    video.picture(&mut rgba, 16, 9).unwrap();
                    pictures.push(time.unwrap());
                }
                Next::Sound(time) => {
                    sounds.push(time.unwrap());
                    samples += video.sound().samples.len() / channels;
                }
                Next::End => return (pictures, sounds, samples),
            }
        }
    }

    #[test]
    fn plays_pictures_and_sound_and_moves_back() {
        for (name, rate, channels) in [("video-aac.mp4", 44_100, 2), ("video-opus.webm", 48_000, 1)]
        {
            let data = fixture(name);
            let mut video = Video::open(std::io::Cursor::new(&data[..]), true).unwrap();
            assert_eq!((video.width, video.height), (160, 90), "{name}");
            assert_eq!(video.sound, Some((rate, channels)), "{name}");
            assert!(
                video
                    .duration_ms
                    .is_some_and(|ms| (1900..=2100).contains(&ms)),
                "{name}"
            );
            let (pictures, sounds, samples) = timeline(&mut video);
            assert_eq!(pictures.len(), 50, "{name}: 2 s at 25 fps");
            assert!(
                pictures.windows(2).all(|pair| pair[1] - pair[0] == 40),
                "{name}: in order"
            );
            assert!(sounds.windows(2).all(|pair| pair[0] < pair[1]), "{name}");
            let seconds = samples as f64 / f64::from(rate);
            assert!(
                (1.9..2.2).contains(&seconds),
                "{name}: {seconds} s of sound"
            );
            video.seek(1000).unwrap();
            let (again, _, _) = timeline(&mut video);
            assert_eq!(again.first(), Some(&0), "{name}: from the keyframe before");
            assert_eq!(again.last(), pictures.last(), "{name}");
        }
        let data = fixture("video-aac.mp4");
        let mut silent = Video::open(std::io::Cursor::new(&data[..]), false).unwrap();
        assert_eq!(silent.sound, None);
        assert_eq!(timeline(&mut silent).1, Vec::<u64>::new());
    }

    #[test]
    fn reads_on_to_sound_keeping_the_pictures() {
        let data = fixture("video-fragmented.mp4");
        let mut video = Video::open(std::io::Cursor::new(&data[..]), true).unwrap();
        let (mut sounds, mut samples) = (vec![], 0);
        while let Some(time) = video.decode_sound().unwrap() {
            sounds.push(time.unwrap());
            samples += video.sound().samples.len() / 2;
        }
        assert!(sounds.windows(2).all(|pair| pair[0] < pair[1]));
        let seconds = samples as f64 / 44_100.0;
        assert!((1.9..2.2).contains(&seconds), "{seconds} s of sound");
        let (pictures, later, _) = timeline(&mut video);
        assert_eq!(pictures.len(), 50);
        assert!(pictures.windows(2).all(|pair| pair[1] - pair[0] == 40));
        assert_eq!(later, Vec::<u64>::new());
        video.seek(0).unwrap();
        for _ in 0..5 {
            video.decode_sound().unwrap().unwrap();
        }
        video.seek(0).unwrap();
        let (again, _, _) = timeline(&mut video);
        assert_eq!(again, pictures);
        let mut silent = Video::open(std::io::Cursor::new(&data[..]), false).unwrap();
        assert_eq!(silent.decode_sound().unwrap(), None);
        assert_eq!(timeline(&mut silent).0, pictures);
    }
}
