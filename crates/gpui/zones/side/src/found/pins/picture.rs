use std::sync::{Arc, OnceLock};

use gpui::RenderImage;
use image::{Frame, RgbaImage};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};
use selixyyap_gpui_kit::metrics;

static DRAWING: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../common/assets/illustrations/no-pins.svg"
));

static PICTURE: OnceLock<Option<Arc<RenderImage>>> = OnceLock::new();

fn to_straight_bgra(pixel: &mut [u8]) {
    pixel.swap(0, 2);
    let alpha = pixel[3] as f32 / 255.0;
    if alpha > 0.0 {
        for channel in &mut pixel[..3] {
            *channel = (*channel as f32 / alpha) as u8;
        }
    }
}

fn draw() -> Option<Arc<RenderImage>> {
    let tree = Tree::from_data(DRAWING, &Options::default()).ok()?;
    let scale = metrics::PICTURE_SCALE;
    let width = (tree.size().width() * scale) as u32;
    let height = (tree.size().height() * scale) as u32;
    let mut pixmap = Pixmap::new(width, height)?;
    resvg::render(&tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    let mut pixels = pixmap.take();
    pixels.chunks_exact_mut(4).for_each(to_straight_bgra);
    let buffer = RgbaImage::from_raw(width, height, pixels)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
}

pub(super) fn no_pins() -> Option<Arc<RenderImage>> {
    PICTURE.get_or_init(draw).clone()
}
