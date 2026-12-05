use gpui::{Div, Hsla, ParentElement, SharedString, Styled, div, px, relative};

const LINE: f32 = 1.35;

pub fn words(words: impl Into<SharedString>, size: f32, ink: Hsla) -> Div {
    div()
        .w_full()
        .min_w_0()
        .text_size(px(size))
        .line_height(relative(LINE))
        .text_color(ink)
        .child(words.into())
}
