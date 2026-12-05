use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{auth_box, metrics, rgb_color};

pub(crate) fn text(words: impl Into<SharedString>, size: f32, line: f32, ink: u32) -> Div {
    div()
        .min_w_0()
        .text_size(px(size))
        .line_height(px(line))
        .text_color(rgb_color(ink))
        .child(words.into())
}

pub(crate) fn title(words: impl Into<SharedString>) -> Div {
    text(
        words,
        metrics::DISPLAY_TEXT_SIZE,
        metrics::DISPLAY_LINE_HEIGHT,
        auth_box::TITLE,
    )
    .font_weight(FontWeight::SEMIBOLD)
    .text_center()
}

pub(crate) fn body(words: impl IntoElement) -> Div {
    div()
        .min_w_0()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(auth_box::BODY_LINE))
        .text_color(rgb_color(auth_box::BODY))
        .child(words)
}

pub(crate) fn link(
    id: &'static str,
    words: impl Into<SharedString>,
    click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    text(
        words,
        metrics::SMALL_TEXT_SIZE,
        metrics::SMALL_LINE_HEIGHT,
        auth_box::LINK,
    )
    .id(id)
    .cursor_pointer()
    .hover(|style| style.underline())
    .on_click(move |_, window, cx| click(window, cx))
}

pub(crate) fn opens(page: &'static str) -> impl Fn(&mut Window, &mut App) + 'static {
    move |_, cx: &mut App| cx.open_url(page)
}
