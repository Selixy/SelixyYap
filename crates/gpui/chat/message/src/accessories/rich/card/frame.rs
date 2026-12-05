use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{Card, ChatMessage};
use selixyyap_gpui_kit::{color, metrics, rgb_color, theme};

use super::rows::row;
use crate::common::*;

const ACCENT_BAR: f32 = 4.0;

fn card(
    message: &ChatMessage,
    ctx: &ChatContext,
    place: usize,
    card: &Card,
    cx: &App,
) -> AnyElement {
    let rows = card
        .rows
        .iter()
        .enumerate()
        .map(|(index, found)| row(message, ctx, (place, index), found, cx));
    let content = column().min_w_0().gap(px(metrics::SPACE_XS)).children(rows);
    let wide = column()
        .items_start()
        .w_full()
        .max_w(px(BLOCK_WIDTH))
        .py(px(ROW_PADDING));
    if !card.framed {
        return wide.child(content.w_full()).into_any_element();
    }
    let mut frame = panel(cx)
        .flex()
        .max_w_full()
        .overflow_hidden()
        .bg(color(theme(cx).sidebar));
    if let Some(accent) = card.color {
        frame = frame.child(div().w(px(ACCENT_BAR)).flex_none().bg(rgb_color(accent)));
    }
    wide.child(frame.child(content.p(px(metrics::SPACE_MD))))
        .into_any_element()
}

pub(crate) fn cards(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Vec<AnyElement> {
    message
        .cards
        .iter()
        .enumerate()
        .map(|(place, found)| card(message, ctx, place, found, cx))
        .collect()
}
