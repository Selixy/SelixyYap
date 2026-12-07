// Les amis d'un onglet (en ligne ou tous), triés, filtrés, avec le bouton de message.

use gpui::{AnyElement, Context, ElementId, SharedString};
use selixyyap_chat::{
    Surface,
    people::{FriendLine, Status, friend_line},
};
use selixyyap_core::{application::Action, chat::Friend, i18n::tr};
use selixyyap_gpui_kit::Icon;
use selixyyap_gpui_session::Session;

mod filter;

use super::parts::{Face, empty, label, more, on_right, person, round, titled};
use crate::{common::send_on_click, pages::friends::Friends};
use filter::{matches, same_name};

pub(in crate::pages::friends) fn contacts(
    friends: &Friends,
    filter: &str,
    online_only: bool,
    cx: &Context<'_, Friends>,
) -> Vec<AnyElement> {
    let session = &friends.session;
    let state = session.read(cx).state();
    let query = filter.trim().to_lowercase();
    let mut listed: Vec<&Friend> = state
        .friends
        .iter()
        .filter(|friend| matches(friend, &query, online_only))
        .collect();
    listed.sort_by(|a, b| same_name(a, b));
    let title = if online_only {
        tr("contacts.view.online")
    } else {
        tr("contacts.view.all_friends")
    };
    let mut rows = vec![titled(title, listed.len(), cx)];
    if listed.is_empty() {
        let words = tr("common.no_contact_yet");
        rows.push(empty(words, "", cx));
    }
    let chat = Session::chat(session, Surface::Preview, cx);
    for (index, friend) in listed.into_iter().enumerate() {
        let id = ElementId::from(("friend", index));
        let name = SharedString::from(format!("friend-name-{}", friend.id));
        let face = Face {
            id,
            name: friend.nickname.as_deref().unwrap_or(&friend.name),
            photo: friend.avatar.as_deref(),
            decoration: state.cosmetics.decoration(friend.decoration.as_deref()),
        };
        let user = friend.id.clone();
        let open = friends
            .menu
            .as_ref()
            .is_some_and(|opened| opened.user == user);
        let message = round(
            ElementId::from(("friend-message", index)),
            Icon::MessageCircle,
            Some(tr("common.message")),
            cx,
        )
        .on_click(send_on_click(session, move || {
            Action::MessagePerson(user.clone())
        }));
        let shown = (
            friend.presence.map(Status::from),
            label(&name, friend, (&chat, state.cosmetics)),
        );
        let line = FriendLine {
            voice: state.voice_places.get(&friend.id),
            presence: true,
        };
        let row = person(session, face, shown, cx)
            .sublabel(friend_line(friend, line, cx).unwrap_or_else(gpui::div))
            .action(message)
            .action(more(index, &friend.id, open, cx));
        rows.push(on_right(&friend.id, row, cx));
    }
    rows
}
