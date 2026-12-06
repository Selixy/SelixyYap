use gpui::{Hsla, IntoElement, ParentElement, Styled, div, px};

use crate::metrics;

const LEFT: f32 = 631.0;
const TOP: f32 = 25.0;
const PITCH: f32 = 38.0;

pub(super) fn stack(fills: [Hsla; 3]) -> impl IntoElement {
    fills
        .into_iter()
        .enumerate()
        .fold(div(), |layer, (index, fill)| {
            layer.child(
                div()
                    .absolute()
                    .left(px(LEFT))
                    .top(px(TOP + index as f32 * PITCH))
                    .size(px(metrics::PREVIEW_AVATAR))
                    .rounded_full()
                    .bg(fill),
            )
        })
}
