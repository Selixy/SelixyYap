// Les demandes d'ami reçues puis envoyées, avec leurs réponses.

use std::rc::Rc;

use gpui::{AnyElement, App, ElementId, Entity, IntoElement, SharedString};
use selixyyap_core::i18n::tr;
use selixyyap_dialogs::{Waiting, answer_request, waiting_requests};
use selixyyap_gpui_kit::{Icon, IconButton};
use selixyyap_gpui_session::Session;

use super::parts::{Face, empty, person, round, titled};

fn answer(
    session: &Entity<Session>,
    (index, accept): (usize, bool),
    found: &Rc<Waiting>,
    cx: &App,
) -> IconButton {
    let (name, icon, label) = match (accept, found.incoming) {
        (true, _) => ("request-accept", Icon::Check, tr("common.accept")),
        (false, true) => ("request-decline", Icon::X, tr("common.ignore")),
        (false, false) => ("request-cancel", Icon::X, tr("common.cancel")),
    };
    let able = answer_request(session.read(cx).state(), found, accept).is_some();
    let (session, found) = (session.clone(), found.clone());
    round(ElementId::from((name, index)), icon, Some(label), cx)
        .disabled(!able)
        .on_click(move |_, _, cx| {
            session.update(cx, |session, cx| {
                if let Some(action) = answer_request(session.state(), &found, accept) {
                    session.dispatch(action, cx);
                }
            });
        })
}

pub(in crate::pages::friends) fn pending(
    session: &Entity<Session>,
    filter: &str,
    cx: &App,
) -> Vec<AnyElement> {
    let found = waiting_requests(session.read(cx).state(), filter);
    if found.is_empty() {
        return vec![empty(tr("common.no_requests"), "", cx)];
    }
    let (received, sent): (Vec<_>, Vec<_>) = found.into_iter().partition(|found| found.incoming);
    let mut rows = Vec::new();
    let sections = [
        (tr("contacts.pending.received"), received),
        (tr("contacts.pending.sent"), sent),
    ];
    let mut index = 0;
    for (title, requests) in sections {
        if requests.is_empty() {
            continue;
        }
        rows.push(titled(title, requests.len(), cx));
        for request in requests.into_iter().map(Rc::new) {
            let id = ElementId::from(("request", index));
            let shown = Face {
                id,
                name: request.name.as_str(),
                photo: request.avatar.as_deref(),
                decoration: None,
            };
            let accept = request
                .incoming
                .then(|| answer(session, (index, true), &request, cx));
            let decline = answer(session, (index, false), &request, cx);
            let name = SharedString::from(request.name.clone());
            let mut row = person(session, shown, (None, name.clone()), cx).sublabel(name);
            if let Some(accept) = accept {
                row = row.action(accept);
            }
            rows.push(row.action(decline).into_any_element());
            index += 1;
        }
    }
    rows
}
