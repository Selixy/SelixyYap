use gpui::{App, Corners, Div, InteractiveElement, ParentElement, Styled, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::{Level, metrics, rounded_ground, theme};

use super::{face::face, star::star};

pub(super) const HOVERED_MEDIA: &str = "message-media";

pub(in super::super) fn cell(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    cx: &App,
) -> Div {
    let corners = Corners::all(px(metrics::RADIUS_SM));
    rounded_ground(cx, Level::Chat, theme(cx).chat, corners)
        .group(HOVERED_MEDIA)
        .relative()
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .child(face(message, ctx, index, cx))
        .children(star(message, ctx, index, cx))
}
