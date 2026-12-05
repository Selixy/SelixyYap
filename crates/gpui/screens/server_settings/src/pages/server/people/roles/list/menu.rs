use gpui::{AnyElement, Entity, IntoElement};
use selixyyap_core::{
    application::{Action, RoleInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton};
use selixyyap_gpui_session::Session;

use super::row::{Place, stopping};
use crate::common::{Dropdown, MenuHost, Pick, Ui};

fn pick(session: &Entity<Session>, label: &'static str, input: RoleInput) -> Pick {
    let session = session.clone();
    Pick::new(label, move |_, _, cx| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::Roles(input.clone()), cx);
        });
    })
}

fn picks(session: &Entity<Session>, id: &str, place: Place, movable: bool) -> Vec<Pick> {
    let Place {
        index,
        count,
        first_movable,
    } = place;
    let mut picks = Vec::new();
    let move_to = |to: usize| RoleInput::Move {
        role: id.to_owned(),
        to,
    };
    let up = tr("server_settings.list.move_up");
    let down = tr("server_settings.list.move_down");
    picks.push(
        pick(session, up, move_to(index.saturating_sub(1)))
            .disabled(!(movable && index > first_movable)),
    );
    picks.push(pick(session, down, move_to(index + 1)).disabled(!(movable && index + 1 < count)));
    let duplicate = tr("server_settings.list.duplicate_role");
    picks.push(pick(
        session,
        duplicate,
        RoleInput::Duplicate(id.to_owned()),
    ));
    let delete = pick(
        session,
        tr("common.delete"),
        RoleInput::Delete(id.to_owned()),
    );
    picks.push(delete.danger());
    picks
}

pub(super) fn more_button(
    ui: Ui<'_>,
    id: &str,
    place: Place,
    (movable, enabled): (bool, bool),
) -> AnyElement {
    let session = ui.handle.session().clone();
    let id = id.to_owned();
    let open = ui.handle.act(move |screen, event, _| {
        let picks = picks(&session, &id, place, movable);
        screen.open_menu(Dropdown::new(event.position(), picks));
    });
    let button = IconButton::new(("role-more", place.index), Icon::Ellipsis)
        .size(ButtonSize::Sm)
        .disabled(!enabled);
    if enabled {
        button
            .tooltip(tr("common.more"))
            .on_click(stopping(open))
            .into_any_element()
    } else {
        button.into_any_element()
    }
}
