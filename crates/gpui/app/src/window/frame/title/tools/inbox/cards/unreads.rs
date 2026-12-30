use gpui::{AnyElement, App, ElementId, Entity, IntoElement, ParentElement};
use selixyyap_chat::Surface;
use selixyyap_core::{
    application::{Action, AppState},
    i18n::tr,
};
use selixyyap_gpui_kit::{Icon, IconButton};
use selixyyap_gpui_session::Session;

use super::{
    card::{Head, card, head},
    empty::empty,
};
use crate::window::frame::title::tools::inbox::panel::act;

pub(in crate::window::frame::title::tools::inbox) fn unreads(
    session: &Entity<Session>,
    state: &AppState,
    cx: &App,
) -> Vec<AnyElement> {
    let chat = Session::chat(session, Surface::Inbox, cx);
    let cards: Vec<AnyElement> = state
        .inbox_rooms(false)
        .enumerate()
        .map(|(index, room)| {
            let (open, read) = (room.id.clone(), room.id.clone());
            let mark = IconButton::new(ElementId::from(("inbox-room-read", index)), Icon::MarkRead)
                .secondary()
                .tooltip(tr("place_menus.mark_as_read"))
                .on_click(act(session, move || Action::MarkRead(read.clone())));
            let top = Head {
                id: ElementId::from(("inbox-room", index)),
                room: &room.id,
                open: Box::new(act(session, move || Action::OpenFromInbox {
                    room: open.clone(),
                    item: None,
                })),
                buttons: vec![mark],
            };
            card(cx)
                .child(head(state, top, &chat, cx))
                .into_any_element()
        })
        .collect();
    if cards.is_empty() {
        return vec![empty("window_bar.you_re_all_caught_up", None, cx)];
    }
    cards
}
