use gpui::{AnyElement, App, ClickEvent, ClipboardItem, Entity, IntoElement, Window};
use selixyyap_core::{
    application::{Action, RoleInput},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonSize, Icon, IconButton, metrics};
use selixyyap_gpui_session::Session;

use super::row::stopping;
use crate::common::{Dropdown, MenuHost, Pick, Ui};

fn pick(session: &Entity<Session>, label: &'static str, input: RoleInput) -> Pick {
    let session = session.clone();
    Pick::new(label, move |_, _, cx| {
        session.update(cx, |session, cx| {
            session.dispatch(Action::Roles(input.clone()), cx);
        });
    })
}

fn copy_id(id: &str) -> Pick {
    let id = id.to_owned();
    Pick::new(tr("server_settings.list.copy_role_id"), move |_, _, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(id.clone()));
    })
    .icon(Icon::IdFilled)
}

fn groups(
    session: &Entity<Session>,
    id: &str,
    editable: bool,
    developer: bool,
) -> Vec<Vec<Pick>> {
    let mut first = Vec::new();
    if editable {
        let duplicate = tr("server_settings.list.duplicate_role");
        first.push(
            pick(session, duplicate, RoleInput::Duplicate(id.to_owned())).icon(Icon::Duplicate),
        );
    }
    if developer {
        first.push(copy_id(id));
    }
    let mut last = Vec::new();
    if editable {
        let delete = pick(
            session,
            tr("common.delete"),
            RoleInput::Delete(id.to_owned()),
        );
        last.push(delete.icon(Icon::Trash2).danger());
    }
    vec![first, last]
}

pub(crate) fn role_menu(
    ui: Ui<'_>,
    id: &str,
    editable: bool,
) -> Option<impl Fn(&ClickEvent, &mut Window, &mut App) + 'static> {
    let developer = ui.app.state.discord_developer_mode == Some(true);
    if !editable && !developer {
        return None;
    }
    let session = ui.handle.session().clone();
    let id = id.to_owned();
    Some(ui.handle.act(move |screen, event, _| {
        let groups = groups(&session, &id, editable, developer);
        screen.open_menu(Dropdown::grouped(event.position(), groups));
    }))
}

pub(super) fn more_button(ui: Ui<'_>, id: &str, index: usize, editable: bool) -> AnyElement {
    let button = IconButton::new(("role-more", index), Icon::Ellipsis)
        .secondary()
        .size(ButtonSize::Md)
        .glyph_size(metrics::ICON_MEDIUM);
    match role_menu(ui, id, editable) {
        Some(open) => button
            .tooltip(tr("common.more"))
            .on_click(stopping(open))
            .into_any_element(),
        None => button.disabled(true).into_any_element(),
    }
}
