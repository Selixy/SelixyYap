use gpui::{AnyElement, App, ElementId, Entity, IntoElement, SharedString};
use selixyyap_core::i18n::tr;
use selixyyap_dialogs::{Banned, CONTEXT_MENU, blocked_people, unblock};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize};
use selixyyap_gpui_session::Session;

use super::parts::{Face, empty, person, titled};

fn release(session: &Entity<Session>, index: usize, banned: &Banned, cx: &App) -> Button {
    let (network, id) = (banned.network, banned.id.clone());
    let state = session.read(cx).state();
    let able = unblock(state, network, id.clone(), CONTEXT_MENU).is_some();
    let label = if able {
        tr("common.unblock")
    } else {
        tr("common.this_messenger_doesn_t_support_it")
    };
    let session = session.clone();
    Button::new(ElementId::from(("unblock", index)), label)
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm)
        .disabled(!able)
        .on_click(move |_, _, cx| {
            session.update(cx, |session, cx| {
                let state = session.state();
                if let Some(action) = unblock(state, network, id.clone(), CONTEXT_MENU) {
                    session.dispatch(action, cx);
                }
            });
        })
}

pub(in crate::pages::friends) fn blocked(
    session: &Entity<Session>,
    filter: &str,
    cx: &App,
) -> Vec<AnyElement> {
    let found = blocked_people(session.read(cx).state(), filter);
    if found.is_empty() {
        let title = tr("contacts.blocked.no_blocked_contacts");
        return vec![empty(title, "", cx)];
    }
    let mut rows = vec![titled(tr("contacts.blocked.blocked"), found.len(), cx)];
    for (index, banned) in found.into_iter().enumerate() {
        let id = ElementId::from(("banned", index));
        let button = release(session, index, &banned, cx);
        let shown = Face {
            id,
            name: banned.name.as_str(),
            photo: banned.avatar.as_deref(),
            decoration: None,
        };
        let name = SharedString::from(banned.name.clone());
        let row = person(session, shown, (None, name), cx).action(button);
        rows.push(row.into_any_element());
    }
    rows
}
