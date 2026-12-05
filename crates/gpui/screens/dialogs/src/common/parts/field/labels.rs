use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::common::stack;

pub(crate) fn label(words: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::NAV_LINE_HEIGHT))
        .font_weight(FontWeight::MEDIUM)
        .child(words.into())
}

pub(crate) fn labeled(words: impl Into<SharedString>, part: impl IntoElement) -> Div {
    stack().child(label(words)).child(part)
}

pub(crate) fn required(words: impl Into<SharedString>, part: impl IntoElement, cx: &App) -> Div {
    let star = div().text_color(color(theme(cx).danger)).child("*");
    stack()
        .child(label(words).flex().gap(px(metrics::SPACE_XXS)).child(star))
        .child(part)
}

pub(crate) fn chips(words: impl IntoIterator<Item = &'static str>, cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .flex()
        .flex_wrap()
        .gap(px(metrics::SPACE_XS))
        .children(words.into_iter().map(|word| {
            div()
                .px(px(metrics::SPACE_XS))
                .py(px(metrics::SPACE_XXS))
                .rounded(px(metrics::RADIUS_XS))
                .bg(color(theme.sunken))
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .child(word)
        }))
}

pub(crate) fn link(
    id: impl Into<ElementId>,
    words: impl Into<SharedString>,
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    div()
        .id(id)
        .cursor_pointer()
        .text_color(color(theme(cx).link))
        .child(words.into())
        .on_click(click)
}
