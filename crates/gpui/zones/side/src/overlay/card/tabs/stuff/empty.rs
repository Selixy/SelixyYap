use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::{color, metrics, theme};

pub fn empty(words: &str, cx: &App) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(words.to_owned())
}
