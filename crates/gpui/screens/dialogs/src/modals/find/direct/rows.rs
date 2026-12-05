use gpui::{Context, ElementId, Entity, SharedString};
use selixyyap_chat::{Surface, people::Avatar};
use selixyyap_core::application::{Action, NewDm};
use selixyyap_gpui_kit::{Glyph, Icon, ListItem, color, metrics, theme};
use selixyyap_gpui_session::Session;

use super::Direct;
use crate::common::{Host, clicked};

const FACE: f32 = 32.0;

pub(super) fn rows(
    asked: &NewDm,
    session: &Entity<Session>,
    cx: &Context<'_, Host<Direct>>,
) -> Vec<ListItem> {
    let chat = Session::chat(session, Surface::Preview, cx);
    let accent = color(theme(cx).accent);
    asked
        .people()
        .enumerate()
        .map(|(index, person)| {
            let ticked = asked.chosen.iter().any(|chosen| chosen.id == person.id);
            let id = person.id.clone();
            let picture = Avatar::new(
                ElementId::from(("direct-face", index)),
                person.name.clone(),
                chat.clone(),
            )
            .size(FACE)
            .picture(person.avatar.as_deref());
            let row = ListItem::new(ElementId::from(("direct-row", index)))
                .leading(picture)
                .label(SharedString::from(person.name.clone()))
                .sublabel(SharedString::from(person.detail.clone()))
                .selected(ticked)
                .on_click(clicked(
                    move |_: &mut Direct| Some(Action::ToggleNewDm(id.clone())),
                    cx,
                ));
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
