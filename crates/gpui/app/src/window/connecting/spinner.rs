use std::{io::Cursor, sync::Arc};

use gpui::{ImageSource, InteractiveElement, IntoElement, RenderImage, Styled, img, px};
use image::{AnimationDecoder, codecs::webp::WebPDecoder};
use selixyyap_gpui_kit::metrics;

static ANIMATION: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../common/assets/animations/connecting.webp"
));

pub(super) fn decode() -> Option<Arc<RenderImage>> {
    let decoder = WebPDecoder::new(Cursor::new(ANIMATION)).ok()?;
    let mut frames = decoder.into_frames().collect_frames().ok()?;
    for frame in &mut frames {
        for pixel in frame.buffer_mut().chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
    }
    Some(Arc::new(RenderImage::new(frames)))
}

pub(super) fn spinner(image: Arc<RenderImage>) -> impl IntoElement {
    img(ImageSource::Render(image))
        .id("connecting-spinner")
        .size(px(metrics::CONNECTING_SPINNER))
}
