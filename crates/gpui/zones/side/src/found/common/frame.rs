use gpui::{
    App, Div, FontWeight, ParentElement, SharedString, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, Spinner, color, metrics, positive_text_color, theme};

const NOTE_ICON: f32 = 40.;

pub fn head(icon: Icon, title: impl Into<SharedString>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .w_full()
        .p(px(metrics::SPACE_MD))
        .border_b_1()
        .border_color(color(theme.outline_chat))
        .child(Glyph::new(icon).color(color(theme.secondary)))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_size(px(metrics::TITLE_TEXT_SIZE))
                .line_height(px(metrics::TITLE_LINE_HEIGHT))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color(theme.text))
                .child(title.into()),
        )
}

fn centered(words: String, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .w_full()
        .px(px(metrics::SPACE_LG))
        .py(px(metrics::SPACE_LG))
        .text_center()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).muted))
        .child(div().w_full().child(words))
}

pub fn note(icon: Option<Icon>, words: impl Into<String>, loud: bool, cx: &App) -> Div {
    let glyph = icon.map(|icon| {
        Glyph::new(icon)
            .size(NOTE_ICON)
            .color(color(theme(cx).muted))
    });
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .pt(px(metrics::SPACE_MD))
        .children(glyph)
        .child(centered(words.into(), cx).when(loud, |words| {
            words
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme(cx).text))
        }))
}

pub fn waiting(words: &'static str, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .w_full()
        .pt(px(metrics::SPACE_LG))
        .child(Spinner::new("found-waiting"))
        .child(centered(words.to_owned(), cx))
}

pub fn tip(words: &'static str, cx: &App) -> Div {
    let theme = theme(cx);
    let pro = div()
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(positive_text_color(cx))
        .child(tr("header_popovers.protip"));
    let body = div()
        .line_height(px(metrics::TINY_LINE_HEIGHT))
        .text_color(color(theme.secondary))
        .child(words);
    div()
        .flex()
        .flex_none()
        .flex_col()
        .items_center()
        .w_full()
        .p(px(metrics::SPACE_MD))
        .bg(color(theme.button_default))
        .text_center()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .child(
            div()
                .py(px(metrics::PROTIP_PADDING))
                .child(pro)
                .child(body),
        )
}
