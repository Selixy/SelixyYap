use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{Glyph, Icon, Spinner, color, metrics, theme};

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

pub fn note(icon: Option<Icon>, words: impl Into<String>, cx: &App) -> Div {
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
        .child(centered(words.into(), cx))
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
