use gpui::{FontWeight, Hsla, IntoElement, ParentElement, SharedString, Styled, div, px};

use crate::metrics;

const LEFT: f32 = 81.0;
const AVATAR_LEFT: f32 = 25.0;
const BUTTON_LEFT: f32 = 531.0;
const BUTTON_WIDTH: f32 = 132.0;
const BUTTON_HEIGHT: f32 = 32.0;

pub(super) fn header(name: &SharedString, time: &SharedString, top: f32, ink: (Hsla, Hsla)) -> impl IntoElement {
    div()
        .absolute()
        .left(px(LEFT))
        .top(px(top))
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink.0)
                .child(name.clone()),
        )
        .child(
            div()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(ink.1)
                .child(time.clone()),
        )
}

pub(super) fn avatar(top: f32, ink: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .left(px(AVATAR_LEFT))
        .top(px(top))
        .size(px(metrics::AVATAR))
        .rounded_full()
        .bg(ink)
}

pub(super) fn body(words: &SharedString, top: f32, ink: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .left(px(LEFT))
        .top(px(top))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::LINE_HEIGHT))
        .text_color(ink)
        .child(words.clone())
}

pub(super) fn link_body(words: &SharedString, link: &SharedString, top: f32, ink: (Hsla, Hsla)) -> impl IntoElement {
    div()
        .absolute()
        .left(px(LEFT))
        .top(px(top))
        .flex()
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::LINE_HEIGHT))
        .child(div().text_color(ink.0).child(words.clone()))
        .child(div().text_color(ink.1).child(link.clone()))
}

pub(super) fn button_face(words: &SharedString, top: f32, fill: Hsla, ink: Hsla) -> impl IntoElement {
    div()
        .absolute()
        .left(px(BUTTON_LEFT))
        .top(px(top))
        .flex()
        .items_center()
        .justify_center()
        .w(px(BUTTON_WIDTH))
        .h(px(BUTTON_HEIGHT))
        .rounded(px(metrics::RADIUS_XS))
        .bg(fill)
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink)
        .child(words.clone())
}
