use std::{
    marker::PhantomData,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
#[cfg(feature = "discord")]
use std::{sync::Arc, thread::JoinHandle};

use anyhow::Result;

#[cfg(target_os = "linux")]
mod pulse;
#[cfg(target_os = "linux")]
use pulse as platform;

#[cfg(target_os = "windows")]
mod wasapi;
#[cfg(target_os = "windows")]
use wasapi as platform;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod unsupported;
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
use unsupported as platform;

mod silent;

static SILENCED: AtomicBool = AtomicBool::new(cfg!(test));

const TEST_AUDIO: &str = "SELIXYYAP_TEST_AUDIO";

pub fn silence_audio() {
    SILENCED.store(true, Ordering::Relaxed);
}

fn devices() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !SILENCED.load(Ordering::Relaxed)
        || *ASKED.get_or_init(|| std::env::var_os(TEST_AUDIO).is_some())
}

#[cfg(feature = "discord")]
fn endpoint(device: Option<&str>, output: bool) -> String {
    if devices() {
        platform::endpoint(device, output)
    } else {
        String::new()
    }
}

#[cfg(feature = "discord")]
mod lasting;
#[cfg(feature = "discord")]
pub use lasting::{LastingInput, LastingOutput};

#[cfg_attr(
    not(feature = "discord"),
    allow(dead_code, reason = "only Discord uses it")
)]
pub fn raise_thread_priority(thread: &str) {
    raise(thread, Priority::Playback);
}

#[cfg(feature = "discord")]
pub fn raise_capture_priority() {
    raise("microphone", Priority::Capture);
}

#[cfg_attr(
    not(feature = "discord"),
    allow(dead_code, reason = "only Discord uses it")
)]
fn raise(thread: &str, priority: Priority) {
    if priority_off(std::env::var(NO_PRIORITY).ok().as_deref(), thread) {
        tracing::info!(
            thread,
            "an audio thread stays at normal priority, as {NO_PRIORITY} says"
        );
        return;
    }
    match platform::raise_priority(priority) {
        Ok(how) => tracing::info!(thread, how, "an audio thread raised its priority"),
        Err(error) => tracing::info!(thread, %error, "an audio thread stays at normal priority"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(feature = "discord"),
    allow(dead_code, reason = "only Discord uses it")
)]
enum Priority {
    Playback,
    Capture,
}

#[cfg_attr(
    not(feature = "discord"),
    allow(dead_code, reason = "only Discord uses it")
)]
pub const NO_PRIORITY: &str = "SELIXYYAP_VOICE_NO_PRIORITY";

#[cfg_attr(
    not(feature = "discord"),
    allow(dead_code, reason = "only Discord uses it")
)]
fn priority_off(value: Option<&str>, thread: &str) -> bool {
    match value.map(str::trim) {
        None | Some("" | "0") => false,
        Some("1" | "all") => true,
        Some(list) => list.split(',').any(|name| name.trim() == thread),
    }
}

#[cfg(feature = "discord")]
pub struct FullSpeed(());

#[cfg(feature = "discord")]
static FULL_SPEED: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

#[cfg(feature = "discord")]
impl FullSpeed {
    pub fn hold() -> Self {
        let mut held = FULL_SPEED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *held == 0 {
            platform::full_speed(true);
        }
        *held += 1;
        Self(())
    }
}

#[cfg(feature = "discord")]
impl Drop for FullSpeed {
    fn drop(&mut self) {
        let mut held = FULL_SPEED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *held -= 1;
        if *held == 0 {
            platform::full_speed(false);
        }
    }
}

static WINDOWS_EFFECTS: AtomicBool = AtomicBool::new(false);

pub fn set_windows_effects(on: bool) {
    WINDOWS_EFFECTS.store(on, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(any(windows, feature = "discord"))]
fn windows_effects() -> bool {
    WINDOWS_EFFECTS.load(std::sync::atomic::Ordering::Relaxed)
}

pub const AVAILABLE: bool = cfg!(any(target_os = "linux", target_os = "windows"));

pub const RATE: u32 = 48_000;

pub trait Sample: Copy + Default + Send + 'static {
    #[doc(hidden)]
    const FLOAT: bool;
}

impl Sample for i16 {
    const FLOAT: bool = false;
}

impl Sample for f32 {
    const FLOAT: bool = true;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub rate: u32,
    pub channels: u16,
    pub float: bool,
}

impl Format {
    fn of<S: Sample>(rate: u32, channels: u16) -> Self {
        Self {
            rate,
            channels,
            float: S::FLOAT,
        }
    }

    pub fn frame_bytes(self) -> usize {
        usize::from(self.channels) * if self.float { 4 } else { 2 }
    }

    pub fn bytes(self, duration: Duration) -> usize {
        (u128::from(self.rate) * duration.as_micros() / 1_000_000) as usize * self.frame_bytes()
    }
}

fn bytes<S: Sample>(samples: &[S]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(samples.as_ptr().cast(), size_of_val(samples)) }
}

fn bytes_mut<S: Sample>(samples: &mut [S]) -> &mut [u8] {
    unsafe { std::slice::from_raw_parts_mut(samples.as_mut_ptr().cast(), size_of_val(samples)) }
}

pub struct Output<S: Sample> {
    stream: OutputStream,
    _samples: PhantomData<S>,
}

enum OutputStream {
    Device(platform::Output),
    Silent(silent::Output),
}

impl<S: Sample> Output<S> {
    pub fn open(
        speaker: Option<&str>,
        name: &'static str,
        rate: u32,
        channels: u16,
        queue: Option<Duration>,
    ) -> Result<Self> {
        let format = Format::of::<S>(rate, channels);
        let stream = if devices() {
            OutputStream::Device(platform::Output::open(speaker, name, format, queue)?)
        } else {
            OutputStream::Silent(silent::Output::open(format, queue))
        };
        Ok(Self {
            stream,
            _samples: PhantomData,
        })
    }

    pub fn open_or_default(
        speaker: Option<&str>,
        name: &'static str,
        rate: u32,
        channels: u16,
        queue: Option<Duration>,
    ) -> Result<Self> {
        match Self::open(speaker, name, rate, channels, queue) {
            Err(error) if speaker.is_some() => {
                tracing::warn!(
                    error = format!("{error:#}"),
                    stream = name,
                    "playing on the default speakers"
                );
                Self::open(None, name, rate, channels, queue)
            }
            opened => opened,
        }
    }

    pub fn write(&mut self, samples: &[S]) -> Result<()> {
        match &mut self.stream {
            OutputStream::Device(stream) => stream.write(bytes(samples)),
            OutputStream::Silent(stream) => {
                stream.write(bytes(samples));
                Ok(())
            }
        }
    }

    pub fn drain(&mut self) -> Result<()> {
        match &mut self.stream {
            OutputStream::Device(stream) => stream.drain(),
            OutputStream::Silent(stream) => {
                stream.drain();
                Ok(())
            }
        }
    }

    #[cfg_attr(
        not(feature = "discord"),
        allow(dead_code, reason = "only Discord uses it")
    )]
    pub fn flush(&mut self) {
        match &mut self.stream {
            OutputStream::Device(stream) => stream.flush(),
            OutputStream::Silent(stream) => stream.flush(),
        }
    }

    #[cfg_attr(
        not(feature = "discord"),
        allow(dead_code, reason = "only Discord uses it")
    )]
    pub fn latency(&self) -> Duration {
        match &self.stream {
            OutputStream::Device(stream) => stream.latency(),
            OutputStream::Silent(stream) => stream.latency(),
        }
    }
}

pub struct Input<S: Sample> {
    stream: InputStream,
    _samples: PhantomData<S>,
}

enum InputStream {
    Device(platform::Input),
    Silent(silent::Input),
}

impl<S: Sample> Input<S> {
    pub fn open(
        microphone: Option<&str>,
        name: &'static str,
        rate: u32,
        channels: u16,
        fragment: Duration,
    ) -> Result<Self> {
        let format = Format::of::<S>(rate, channels);
        let stream = if devices() {
            InputStream::Device(platform::Input::open(microphone, name, format, fragment)?)
        } else {
            InputStream::Silent(silent::Input::open(format))
        };
        Ok(Self {
            stream,
            _samples: PhantomData,
        })
    }

    pub fn read(&mut self, samples: &mut [S]) -> Result<()> {
        match &mut self.stream {
            InputStream::Device(stream) => stream.read(bytes_mut(samples)),
            InputStream::Silent(stream) => {
                stream.read(bytes_mut(samples));
                Ok(())
            }
        }
    }
}

#[cfg(feature = "discord")]
pub enum Heard<'a> {
    Started {
        source: u32,
        process: Option<u32>,
    },
    Samples {
        source: u32,
        samples: &'a [f32],
    },
    Stopped {
        source: u32,
    },
}

#[cfg(feature = "discord")]
pub fn others(
    skip: fn(&str) -> bool,
    heard: impl FnMut(Heard<'_>) + Send + 'static,
    stop: Arc<AtomicBool>,
) -> Result<JoinHandle<()>> {
    if !devices() {
        anyhow::bail!("SelixyYap hears no other applications in tests");
    }
    platform::others(skip, Box::new(heard), stop)
}

#[cfg(feature = "discord")]
type Hear = Box<dyn FnMut(Heard<'_>) + Send>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_priority_switch_names_threads() {
        for unset in [None, Some(""), Some("0")] {
            assert!(!priority_off(unset, "call"));
        }
        assert!(priority_off(Some("1"), "speakers"));
        assert!(priority_off(Some("all"), "call"));
        assert!(priority_off(Some("call"), "call"));
        assert!(!priority_off(Some("call"), "speakers"));
        assert!(priority_off(Some("call, speakers"), "speakers"));
    }

    #[test]
    fn formats_count_their_bytes() {
        let stereo = Format::of::<i16>(RATE, 2);
        assert_eq!(stereo.frame_bytes(), 4);
        assert_eq!(stereo.bytes(Duration::from_millis(60)), 11_520);
        let video = Format::of::<f32>(RATE, 2);
        assert_eq!(video.bytes(Duration::from_millis(100)), 38_400);
        let meter = Format::of::<i16>(16_000, 1);
        assert_eq!(meter.bytes(Duration::from_millis(20)), 640);
    }

    #[test]
    #[ignore = "needs SELIXYYAP_TEST_AUDIO and a sound server whose default input hears its default output"]
    fn hears_what_it_plays() {
        let block = RATE as usize / 100;
        let mut input =
            Input::<i16>::open(None, "Test input", RATE, 1, Duration::from_millis(10)).unwrap();
        let mut heard = vec![0i16; RATE as usize * 2];
        for chunk in heard[..RATE as usize * 3 / 10].chunks_mut(block) {
            input.read(chunk).unwrap();
        }
        let playing = std::thread::spawn(play_tone);
        for chunk in heard.chunks_mut(block) {
            input.read(chunk).unwrap();
        }
        playing.join().unwrap();
        let peak = heard
            .iter()
            .map(|sample| sample.unsigned_abs())
            .max()
            .unwrap();
        let crossings = heard
            .windows(2)
            .filter(|pair| (pair[0] < 0) != (pair[1] < 0))
            .count();
        let loud = |sample: &i16| sample.unsigned_abs() > 1000;
        let at = |index: Option<usize>| index.map(|index| index as f32 / RATE as f32);
        let (first, last) = (heard.iter().position(loud), heard.iter().rposition(loud));
        eprintln!(
            "peak {peak}, {crossings} zero crossings, heard from {:?} s to {:?} s",
            at(first),
            at(last)
        );
        assert!(peak > 6000, "heard too little: peak {peak}");
        assert!(
            (800..960).contains(&crossings),
            "not all of the tone: {crossings} crossings"
        );
    }

    fn tone(at: usize) -> f32 {
        0.25 * (at as f32 * 440.0 * std::f32::consts::TAU / RATE as f32).sin()
    }

    fn play_tone() {
        let mut output =
            Output::<f32>::open(None, "Test tone", RATE, 2, Some(Duration::from_millis(60)))
                .unwrap();
        let mut frame = [0f32; RATE as usize / 50 * 2];
        for start in (0..RATE as usize).step_by(frame.len() / 2) {
            for (at, pair) in frame.chunks_exact_mut(2).enumerate() {
                pair.fill(tone(start + at));
            }
            output.write(&frame).unwrap();
        }
        output.drain().unwrap();
    }

    #[test]
    #[ignore = "plays a tone"]
    fn plays_a_tone() {
        play_tone();
    }

    #[cfg(feature = "discord")]
    #[test]
    #[ignore = "needs SELIXYYAP_TEST_AUDIO and a sound server that hears other applications"]
    fn hears_other_applications() {
        use std::sync::{Mutex, atomic::Ordering};

        let heard = Arc::new(Mutex::new(Vec::<f32>::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let into = heard.clone();
        let hearing = others(
            |_| false,
            move |heard| {
                if let Heard::Samples { samples, .. } = heard {
                    into.lock().unwrap().extend_from_slice(samples);
                }
            },
            stop.clone(),
        )
        .unwrap();
        let loudest = |heard: &[f32]| {
            heard
                .iter()
                .fold(0f32, |peak, sample| peak.max(sample.abs()))
        };
        play_tone();
        std::thread::sleep(Duration::from_millis(300));
        let own = loudest(&std::mem::take(&mut *heard.lock().unwrap()));
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "audio_io::tests::plays_a_tone",
                "--exact",
                "--ignored",
                "--quiet",
            ])
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(child.success());
        std::thread::sleep(Duration::from_millis(300));
        stop.store(true, Ordering::Relaxed);
        hearing.join().unwrap();
        let other = heard.lock().unwrap().clone();
        let crossings = other
            .chunks_exact(2)
            .map(|pair| pair[0])
            .collect::<Vec<_>>()
            .windows(2)
            .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
            .count();
        eprintln!(
            "own tone peak {own}, other's peak {}, {crossings} crossings in {} frames",
            loudest(&other),
            other.len() / 2
        );
        assert!(own < 0.01, "heard its own tone");
        assert!(loudest(&other) > 0.2, "didn't hear the other's tone");
        assert!((800..960).contains(&crossings), "not all of the tone");
    }

    #[test]
    fn samples_are_their_bytes() {
        let samples = [1i16, -2];
        assert_eq!(
            bytes(&samples),
            [1i16.to_ne_bytes(), (-2i16).to_ne_bytes()].concat()
        );
        let mut floats = [0f32; 2];
        bytes_mut(&mut floats)[..4].copy_from_slice(&0.5f32.to_ne_bytes());
        assert_eq!(floats, [0.5, 0.0]);
    }
}
