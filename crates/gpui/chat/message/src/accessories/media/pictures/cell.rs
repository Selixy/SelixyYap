use gpui::{App, Corners, Div, InteractiveElement, ParentElement, Stateful, Styled, div, px};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{
    chat::{ChatMessage, Delivery, Fetch, Placement},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Level, color, metrics, rounded_ground, theme};

use crate::common::*;

const PLAY_SIZE: f32 = 48.0;

fn notice(words: &'static str, cx: &App) -> Div {
    div()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(words)
}

fn event(message: &ChatMessage, ctx: &ChatContext, index: usize) -> ChatEvent {
    let page = match message.attachments[index].placement {
        Placement::Embed(place) => message
            .embeds
            .get(place)
            .filter(|embed| embed.video && !embed.url.is_empty()),
        _ => None,
    };
    match page {
        Some(embed) if !covered(message, ctx, index) => ChatEvent::Url(embed.url.clone()),
        _ => attachment_event(message, ctx, index),
    }
}

fn play(cx: &App) -> Div {
    let badge = div()
        .size(px(PLAY_SIZE))
        .rounded_full()
        .bg(color(theme(cx).tooltip))
        .flex()
        .items_center()
        .justify_center()
        .child(Glyph::new(Icon::Play).size(metrics::ICON_MEDIUM));
    div()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(badge)
}

fn face(message: &ChatMessage, ctx: &ChatContext, index: usize, cx: &App) -> Stateful<Div> {
    let attachment = &message.attachments[index];
    let face = match message.delivery {
        Delivery::Sent => pressable(("picture", index), ctx, event(message, ctx, index)),
        _ => div().id(("picture", index)),
    }
    .size_full();
    if covered(message, ctx, index) {
        return face.child(notice(tr("common.spoiler"), cx));
    }
    if attachment.fetch == Fetch::Locked {
        return face.child(notice(tr("message.attachments.download"), cx));
    }
    let face = match preview(ctx, message, index) {
        Some(picture) => face.child(filling(picture).rounded(px(metrics::RADIUS_SM))),
        None if attachment.preview_failed => {
            face.child(notice(tr("message.attachments.preview_unavailable"), cx))
        }
        None => face,
    };
    let poster = matches!(attachment.placement, Placement::Embed(place)
        if message.embeds.get(place).is_some_and(|embed| embed.video));
    if attachment.video || poster {
        face.child(play(cx))
    } else {
        face
    }
}

pub(super) fn cell(message: &ChatMessage, ctx: &ChatContext, index: usize, cx: &App) -> Div {
    let corners = Corners::all(px(metrics::RADIUS_SM));
    rounded_ground(cx, Level::Chat, theme(cx).chat, corners)
        .overflow_hidden()
        .rounded(px(metrics::RADIUS_SM))
        .child(face(message, ctx, index, cx))
}
