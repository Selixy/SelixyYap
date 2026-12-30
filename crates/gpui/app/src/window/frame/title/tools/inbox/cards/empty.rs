use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{color, metrics, theme};

pub(super) fn empty(title: &'static str, words: Option<&'static str>, cx: &App) -> AnyElement {
    let colors = theme(cx);
    let words = words.map(|words| {
        div()
            .text_color(color(colors.secondary))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .child(tr(words))
    });
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .py(px(metrics::EMPTY_STATE_PADDING))
        .text_center()
        .child(
            div()
                .text_color(color(colors.text))
                .text_size(px(metrics::DISPLAY_TEXT_SIZE))
                .line_height(px(metrics::DISPLAY_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .child(tr(title)),
        )
        .children(words)
        .into_any_element()
}
