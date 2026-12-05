use gpui::{SharedString, Styled, px};
use selixyyap_chat::ChatEvent;
use selixyyap_core::chat::{ChatMember, Presence};
use selixyyap_gpui_kit::{ListItem, metrics};

use super::{
    RowLook,
    parts::{face, name, status},
};

pub(super) const ROW_HEIGHT: f32 = metrics::LIST_ITEM_TALL_HEIGHT;
pub(super) const ROW_MARGIN: f32 = 1.;
const ROW_INNER: f32 = ROW_HEIGHT - 2. * ROW_MARGIN;
const FACE_GAP: f32 = metrics::SPACE_SM;

pub(super) fn member_row(look: &RowLook, member: &ChatMember) -> ListItem {
    let (chat, menu) = (look.chat.clone(), look.chat.clone());
    let (user, asked) = (member.id.clone(), member.id.clone());
    let item = ListItem::new(SharedString::from(format!("member-{}", member.id)))
        .leading(face(look, member, ROW_INNER))
        .label(name(look, member))
        .muted(member.presence == Some(Presence::Offline))
        .on_click(move |_, window, cx| {
            chat.emit(&ChatEvent::Person(user.clone()), window, cx);
        })
        .on_context_menu(move |event, window, cx| {
            let event = ChatEvent::PersonMenu {
                user: asked.clone(),
                position: event.position,
            };
            menu.emit(&event, window, cx);
        })
        .h(px(ROW_INNER))
        .min_h(px(ROW_INNER))
        .gap(px(FACE_GAP));
    match status(look, member) {
        Some(status) => item.sublabel(status),
        None => item,
    }
}
