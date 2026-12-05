use gpui::{Div, ParentElement, Styled, div, px, relative};
use selixyyap_gpui_kit::color;

use crate::inline::Pen;

const RADIUS: f32 = 4.0;
const PADDING_SCALE: f32 = 0.5;
const MAX_WIDTH: f32 = 0.9;

pub(super) fn boxed(text: Div, pen: &Pen) -> Div {
    div()
        .w_full()
        .max_w(relative(MAX_WIDTH))
        .p(px(pen.size * PADDING_SCALE))
        .bg(color(pen.theme.panel))
        .border_1()
        .border_color(color(pen.theme.line))
        .rounded(px(RADIUS))
        .child(text)
}
