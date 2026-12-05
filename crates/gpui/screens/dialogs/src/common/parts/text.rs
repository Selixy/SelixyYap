use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{color, metrics, theme};

pub(crate) fn heading(words: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::BOLD)
        .text_color(color(theme(cx).muted))
        .child(words.into())
}

pub(crate) fn note(words: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).secondary))
        .child(words.into())
}

pub(crate) fn problem(words: impl Into<SharedString>, cx: &App) -> Div {
    note(words, cx).text_color(color(theme(cx).danger))
}

pub(crate) fn stack() -> Div {
    div().flex().flex_col().w_full().gap(px(metrics::SPACE_XS))
}
