use gpui::{Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use crate::ui::Ui;

pub fn title<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TITLE_TEXT_SIZE))
        .line_height(px(metrics::TITLE_LINE_HEIGHT))
        .font_weight(FontWeight::BOLD)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}

pub fn heading<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .font_weight(FontWeight::BOLD)
        .text_color(ui.ink(|theme| theme.muted))
        .child(words.into())
}

pub fn note<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(ui.ink(|theme| theme.secondary))
        .child(words.into())
}

pub fn problem<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Div {
    note(ui, words).text_color(ui.ink(|theme| theme.danger))
}

pub fn label<S>(ui: Ui<'_, S>, words: impl Into<SharedString>) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}
