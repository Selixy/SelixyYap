use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_people::{Avatar, Name};
use selixyyap_core::{
    chat::UsedCommand,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::ABOVE_HEIGHT;
use crate::{common::*, message::row::Message};

pub(crate) fn used(view: &Message, command: &UsedCommand, cx: &App) -> AnyElement {
    let theme = theme(cx);
    let ctx = view.ctx.clone();
    let avatar = Avatar::new("used-avatar", command.user.clone(), ctx.clone())
        .size(SMALL_AVATAR)
        .picture(command.avatar.as_deref());
    let mut name = Name::new("used-name", command.user.clone(), ctx)
        .color(command.color)
        .size(metrics::SMALL_TEXT_SIZE);
    if !command.sender.is_empty() {
        name = name.user(user_of(&command.sender));
    }
    let muted = color(theme.muted);
    let target = command
        .target
        .as_ref()
        .filter(|target| !target.is_empty())
        .map(|target| i18n::fill(tr("message.on"), &[target]));
    let link = div()
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(theme.link))
        .child(command.name.clone());
    line()
        .w_full()
        .h(px(ABOVE_HEIGHT))
        .overflow_hidden()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .child(avatar)
        .child(name)
        .child(div().text_color(muted).child(tr("message.used")))
        .child(link)
        .children(target.map(|target| div().text_color(muted).child(target)))
        .into_any_element()
}
