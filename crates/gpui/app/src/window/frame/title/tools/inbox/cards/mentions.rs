use gpui::{AnyElement, App, ElementId, Entity, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{Message, Surface};
use selixyyap_core::{
    application::{Action, AppState, Inbox, Mention},
    i18n::tr,
};
use selixyyap_gpui_kit::{Icon, IconButton, Spinner, metrics};
use selixyyap_gpui_session::Session;

use super::{
    card::{Head, card, head},
    empty::empty,
};
use crate::window::frame::title::tools::inbox::panel::act;

fn buttons(session: &Entity<Session>, mention: &Mention, index: usize) -> Vec<IconButton> {
    let (room, item) = (mention.room.clone(), mention.message.item.clone());
    let read = item.clone();
    vec![
        IconButton::new(ElementId::from(("inbox-jump", index)), Icon::ChatArrowRight)
            .secondary()
            .tooltip(tr("window_bar.jump_to_message"))
            .on_click(act(session, move || Action::OpenFromInbox {
                room: room.clone(),
                item: Some(item.clone()),
            })),
        IconButton::new(ElementId::from(("inbox-read", index)), Icon::MarkRead)
            .secondary()
            .tooltip(tr("place_menus.mark_as_read"))
            .on_click(act(session, move || Action::DeleteMention(read.clone()))),
    ]
}

pub(in crate::window::frame::title::tools::inbox) fn mentions(
    session: &Entity<Session>,
    state: &AppState,
    inbox: &Inbox,
    cx: &App,
) -> Vec<AnyElement> {
    if inbox.mentions.is_empty() {
        if inbox.loading {
            return vec![Spinner::new("inbox-loading").into_any_element()];
        }
        return vec![empty(
            "window_bar.no_recent_mentions",
            Some("window_bar.check_back_when_people_reply_or_tag_you"),
            cx,
        )];
    }
    let chat = Session::chat(session, Surface::Inbox, cx);
    inbox
        .mentions
        .iter()
        .enumerate()
        .map(|(index, mention)| {
            let (room, item) = (mention.room.clone(), mention.message.item.clone());
            let top = Head {
                id: ElementId::from(("inbox-mention", index)),
                room: &mention.room,
                open: Box::new(act(session, move || Action::OpenFromInbox {
                    room: room.clone(),
                    item: Some(item.clone()),
                })),
                buttons: buttons(session, mention, index),
            };
            card(cx)
                .child(head(state, top, &chat, cx))
                .child(
                    div()
                        .py(px(metrics::SPACE_SM))
                        .child(Message::new(mention.message.clone(), chat.clone())),
                )
                .into_any_element()
        })
        .collect()
}
