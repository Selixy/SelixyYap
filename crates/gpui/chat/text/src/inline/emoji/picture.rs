use std::sync::Arc;

use gpui::{Bounds, Corners, Pixels, RenderImage, Size, Window, point, px, size};
use selixyyap_gpui_kit::metrics;
use selixyyap_markdown::EMOJI_SCALE;

pub(crate) fn emoji_side(text_size: f32) -> f32 {
    let scale = if text_size < metrics::TEXT_SIZE {
        metrics::EMOJI_TEXT_SCALE
    } else {
        EMOJI_SCALE
    };
    (text_size * scale).round()
}

fn fitted(width: f32, height: f32, side: f32) -> Size<Pixels> {
    let longest = width.max(height).max(1.0);
    size(px(side * width / longest), px(side * height / longest))
}

pub(crate) fn paint_emoji(
    image: &Arc<RenderImage>,
    slot: Bounds<Pixels>,
    side: f32,
    window: &mut Window,
) {
    let source = image.size(0);
    let shown = fitted(
        i32::from(source.width) as f32,
        i32::from(source.height) as f32,
        side,
    );
    let center = slot.center();
    let origin = point(center.x - shown.width / 2.0, center.y - shown.height / 2.0);
    let bounds = Bounds {
        origin,
        size: shown,
    };
    window
        .paint_image(bounds, Corners::default(), image.clone(), 0, false)
        .ok();
}
