use gpui::{Div, Hsla, Styled, div, px};
use selixyyap_look::DotFrame;

pub(super) fn place(frame: DotFrame) -> Div {
    div()
        .absolute()
        .left(px(frame.left))
        .top(px(frame.top))
        .w(px(frame.width))
        .h(px(frame.height))
}

pub(super) fn block(part: DotFrame, radius: f32, fill: Hsla) -> Div {
    place(part).rounded(px(radius)).bg(fill)
}
