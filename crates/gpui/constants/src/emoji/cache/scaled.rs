use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage, imageops};

use crate::emoji::pack::png;

const SOURCE_SIDE: u32 = 72;

fn premultiplied(bitmap: &mut RgbaImage) {
    for pixel in bitmap.pixels_mut() {
        let alpha = u32::from(pixel[3]);
        for channel in &mut pixel.0[..3] {
            *channel = ((u32::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
}

fn straight(bitmap: &mut RgbaImage) {
    for pixel in bitmap.pixels_mut() {
        let alpha = u32::from(pixel[3]);
        if alpha == 0 {
            continue;
        }
        for channel in &mut pixel.0[..3] {
            *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
        }
    }
}

pub(super) fn render(emoji: &str, pixels: u32) -> Option<Arc<RenderImage>> {
    let decoded = image::load_from_memory_with_format(png(emoji)?, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let mut bitmap = if pixels < SOURCE_SIDE {
        let mut source = decoded;
        premultiplied(&mut source);
        let mut scaled = imageops::resize(&source, pixels, pixels, imageops::FilterType::Lanczos3);
        straight(&mut scaled);
        scaled
    } else {
        decoded
    };
    for pixel in bitmap.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(bitmap)])))
}
