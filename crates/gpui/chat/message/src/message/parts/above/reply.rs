use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::{ChatEvent, Density};
use selixyyap_chat_people::{Avatar, Badge, BadgeKind, Name};
use selixyyap_core::chat::Reply;
use selixyyap_gpui_kit::{color, metrics, theme};

use super::used;
use crate::{common::*, message::row::Message};

pub(crate) const ABOVE_HEIGHT: f32 = 22.0;
const SPINE_LEFT: f32 = metrics::MESSAGE_MARGIN + metrics::AVATAR / 2.0;
const SPINE_WIDTH: f32 = metrics::MESSAGE_CONTENT_LEFT - SPINE_LEFT - metrics::SPACE_XXS;
const SPINE_HEIGHT: f32 = 12.0;
const SPINE_STROKE: f32 = 2.0;
const SPINE_RADIUS: f32 = 6.0;

pub(crate) fn above(view: &Message, cx: &App) -> Option<AnyElement> {
    let line = match (&view.message.reply, &view.message.used) {
        (Some(reply), _) => quote(view, reply, cx),
        (None, Some(command)) => used(view, command, cx),
        (None, None) => return None,
    };
    let mut over = div().relative().w_full().h(px(ABOVE_HEIGHT)).child(line);
    if view.ctx.density == Density::Cozy {
        over = over.child(spine(cx));
    }
    Some(over.into_any_element())
}

fn spine(cx: &App) -> Div {
    div()
        .absolute()
        .top(px(ABOVE_HEIGHT / 2.0))
        .left(px(SPINE_LEFT - metrics::MESSAGE_CONTENT_LEFT))
        .w(px(SPINE_WIDTH))
        .h(px(SPINE_HEIGHT))
        .border_color(color(theme(cx).reply_spine))
        .border_l(px(SPINE_STROKE))
        .border_t(px(SPINE_STROKE))
        .rounded_tl(px(SPINE_RADIUS))
}

fn author(view: &Message, reply: &Reply) -> Div {
    if reply.author.is_empty() {
        return div();
    }
    let ctx = view.ctx.clone();
    let avatar = Avatar::new("reply-avatar", reply.author.clone(), ctx.clone())
        .size(SMALL_AVATAR)
        .picture(reply.avatar.as_deref());
    let name = Name::new("reply-name", format!("@{}", reply.author), ctx.clone())
        .color(reply.color)
        .size(metrics::SMALL_TEXT_SIZE);
    let tag = reply
        .tag
        .clone()
        .map(|tag| Badge::new(BadgeKind::Tag(tag), ctx));
    line().flex_none().child(avatar).child(name).children(tag)
}

fn quote(view: &Message, reply: &Reply, cx: &App) -> AnyElement {
    let words = reply.body.split_whitespace().collect::<Vec<_>>().join(" ");
    let preview = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_color(color(theme(cx).secondary))
        .child(words);
    let content = line()
        .w_full()
        .h(px(ABOVE_HEIGHT))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .child(author(view, reply))
        .child(preview);
    match &reply.item {
        Some(item) => {
            let event = ChatEvent::ReplyJump {
                item: item.clone(),
                from: view.message.item.clone(),
            };
            pressable("reply", &view.ctx, event)
                .child(content)
                .into_any_element()
        }
        None => content.into_any_element(),
    }
}
