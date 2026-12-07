use selixyyap_chat_people::{Avatar, Badge, BadgeKind, Name};
use selixyyap_gpui_kit::metrics;

use crate::{common::*, message::row::Message};

pub(crate) fn portrait(view: &Message) -> Avatar {
    let message = &view.message;
    let avatar = Avatar::new("avatar", message.author.clone(), view.ctx.clone())
        .size(metrics::AVATAR)
        .picture(message.avatar.as_deref())
        .decoration(message.decoration.as_deref());
    if message.sender.is_empty() {
        avatar
    } else {
        avatar.user(user_of(&message.sender))
    }
}

pub(crate) fn name(view: &Message) -> Name {
    let message = &view.message;
    let name = Name::new("name", message.author.clone(), view.ctx.clone())
        .color(message.color)
        .style(message.style.as_deref().copied())
        .size(metrics::TEXT_SIZE)
        .hover_group(message.item.clone());
    if message.sender.is_empty() {
        name
    } else {
        name.user(user_of(&message.sender))
    }
}

pub(crate) fn badges(view: &Message) -> Vec<Badge> {
    let message = &view.message;
    let tag = message.tag.clone().map(BadgeKind::Tag);
    let bot = message.bot.then(|| BadgeKind::app(message.verified_app));
    let new_member = message.new_member.then_some(BadgeKind::NewMember);
    [tag, bot, new_member]
        .into_iter()
        .flatten()
        .map(|kind| Badge::new(kind, view.ctx.clone()))
        .collect()
}
