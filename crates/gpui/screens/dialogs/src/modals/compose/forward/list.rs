use gpui::{Context, ElementId, Entity, SharedString};
use selixyyap_chat::Surface;
use selixyyap_core::application::{Action, FORWARD_LIMIT, Forwarding};
use selixyyap_dialogs::forward_found;
use selixyyap_gpui_kit::{Glyph, Icon, ListItem, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::Forward;
use crate::common::{Host, clicked, face, room_icon};

const FACE: f32 = 32.0;

pub(super) fn rows(
    asked: &Forwarding,
    session: &Entity<Session>,
    cx: &Context<'_, Host<Forward>>,
) -> Vec<ListItem> {
    let chat = Session::chat(session, Surface::Preview, cx);
    let found = forward_found(session.read(cx).state(), room_icon);
    let accent = color(theme(cx).accent);
    found
        .into_iter()
        .enumerate()
        .map(|(index, found)| {
            let ticked = asked.chosen.contains(&found.id);
            let able = ticked || asked.chosen.len() < FORWARD_LIMIT;
            let id = ElementId::from(("forward-face", index));
            let shown = face(&found.face, id, &found.name, FACE, &chat, cx);
            let place = found.id;
            let chosen = move |_: &mut Forward| able.then(|| Action::ChooseForward(place.clone()));
            let row = ListItem::new(ElementId::from(("forward-row", index)))
                .leading(shown)
                .label(SharedString::from(found.name))
                .sublabel(SharedString::from(found.place))
                .selected(ticked)
                .muted(!able)
                .on_click(clicked(chosen, cx));
            if !ticked {
                return row;
            }
            row.trailing(
                Glyph::new(Icon::Check)
                    .size(metrics::ICON_SMALL)
                    .color(accent),
            )
        })
        .collect()
}
