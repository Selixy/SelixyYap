use selixyyap_model::chat::*;

pub fn register_moving_pictures() {
    #[cfg(feature = "discord")]
    set_moving_pictures(moving_frames, video_pictures);
}

#[cfg(feature = "discord")]
fn moving_frames(
    file: AnimationReader,
    format: AnimationFormat,
    width: u32,
    height: u32,
) -> Box<dyn Iterator<Item = Vec<u8>>> {
    match format {
        AnimationFormat::Video => crate::sandbox::frames(file, width, height),
        _ => {
            let frames = match file {
                AnimationReader::Memory(data) => {
                    crate::lottie::Frames::new(data.get_ref(), width, height)
                }
                file => {
                    use std::io::Read;
                    let mut data = Vec::new();
                    file.take(crate::lottie::MAX_BYTES as u64 + 1)
                        .read_to_end(&mut data)
                        .ok()
                        .and_then(|_| crate::lottie::Frames::new(&data, width, height))
                }
            };
            match frames {
                Some(frames) => Box::new(frames),
                None => Box::new(std::iter::empty()),
            }
        }
    }
}

#[cfg(feature = "discord")]
fn video_pictures(
    data: &[u8],
    width: u32,
    height: u32,
    kept: Option<&std::path::Path>,
) -> Option<Option<Picture>> {
    crate::video::is_video(data).then(|| {
        crate::sandbox::animation(data, width, height).map(|shown| shown.picture(data, kept))
    })
}

#[cfg(feature = "discord")]
pub fn decode_lottie(data: &[u8], width: u32, height: u32) -> Option<Picture> {
    decode_kept_lottie(data, width, height, None)
}

#[cfg(all(test, feature = "discord"))]
pub fn decode_lottie_at(file: &std::path::Path, width: u32, height: u32) -> Option<Picture> {
    decode_kept_lottie(&std::fs::read(file).ok()?, width, height, Some(file))
}

#[cfg(feature = "discord")]
fn decode_kept_lottie(
    data: &[u8],
    width: u32,
    height: u32,
    kept: Option<&std::path::Path>,
) -> Option<Picture> {
    register_moving_pictures();
    let mut frames = crate::lottie::Frames::new(data, width, height)?;
    Some(Picture {
        width: frames.width,
        height: frames.height,
        rgba: Pixels::new(frames.width, frames.height, frames.next()?),
        animation: Some(Animation::lottie(data, kept, std::mem::take(&mut frames.delays))),
    })
}
