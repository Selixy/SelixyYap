use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Styled,
    div, px,
};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::{base_lower, border_subtle, color, metrics, theme};

use super::{
    body::{body, whole_body},
    footer::{footer, whole_footer},
};
use crate::common::*;

pub(crate) fn previewed(message: &ChatMessage, ctx: &ChatContext, index: usize) -> bool {
    message.attachments[index].text.previews() && !covered(message, ctx, index)
}

pub(crate) fn text_file(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    cx: &App,
) -> AnyElement {
    let frame = column()
        .w_full()
        .max_w(px(metrics::TEXT_PREVIEW_WIDTH))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(color(border_subtle(cx)))
        .bg(color(base_lower(cx)))
        .overflow_hidden()
        .child(body(message, ctx, index, cx))
        .child(footer(message, ctx, index, cx));
    div()
        .w_full()
        .py(px(ROW_PADDING))
        .child(frame)
        .into_any_element()
}

pub fn whole_text(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    viewport: Pixels,
    cx: &App,
) -> AnyElement {
    column()
        .w(px(metrics::TEXT_PREVIEW_MODAL_WIDTH))
        .h(viewport - px(2.0 * metrics::TEXT_PREVIEW_MODAL_MARGIN))
        .pt(px(metrics::SPACE_XS))
        .pb(px(metrics::SPACE_MD))
        .rounded(px(metrics::RADIUS_MD))
        .border_1()
        .border_color(color(border_subtle(cx)))
        .bg(color(theme(cx).raised))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(whole_body(message, ctx, index, cx))
        .child(whole_footer(message, ctx, index, cx))
        .into_any_element()
}
