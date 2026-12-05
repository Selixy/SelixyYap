use gpui::{
    AnyElement, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Ui, note};

pub(crate) fn title(ui: Ui<'_>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TITLE_TEXT_SIZE))
        .line_height(px(metrics::TITLE_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}

pub(crate) fn section_title(ui: Ui<'_>, words: impl Into<SharedString>) -> Div {
    title(ui, words).font_weight(FontWeight::MEDIUM)
}

pub(crate) fn intro(ui: Ui<'_>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}

pub(crate) fn heading(ui: Ui<'_>, words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ui.ink(|theme| theme.text))
        .child(words.into())
}

pub(crate) fn group(
    ui: Ui<'_>,
    words: impl Into<SharedString>,
    about: Option<SharedString>,
    part: impl IntoElement,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_XXS))
        .child(heading(ui, words))
        .children(about.map(|about| note(ui, about)))
        .child(div().pt(px(metrics::SPACE_XXS)).child(part))
        .into_any_element()
}
