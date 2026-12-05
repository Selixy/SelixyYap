use std::sync::Arc;

use gpui::RenderImage;
use image::{Delay, Frame, RgbaImage};
use selixyyap_core::chat::Picture;

pub(super) fn render(picture: &Picture) -> Option<Arc<RenderImage>> {
    let mut frames = Vec::new();
    if let Some(animation) = &picture.animation {
        for (index, frame_bytes) in picture.frames().enumerate() {
            let mut bytes = frame_bytes;
            for pixel in bytes.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
            if let Some(buffer) = RgbaImage::from_raw(picture.width, picture.height, bytes) {
                let delay_ms = animation.delays.get(index).copied().unwrap_or(100);
                let delay = Delay::from_numer_denom_ms(delay_ms, 1);
                frames.push(Frame::from_parts(buffer, 0, 0, delay));
            }
        }
    }
    if frames.is_empty() {
        let mut bytes = picture.rgba.to_vec();
        for pixel in bytes.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        let buffer = RgbaImage::from_raw(picture.width, picture.height, bytes)?;
        frames.push(Frame::new(buffer));
    }
    Some(Arc::new(RenderImage::new(frames)))
}
