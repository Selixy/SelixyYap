// The menu's groups of entries, in the order Discord's client uses.
use gpui::{App, Entity};
use selixyyap_core::application::{Application, MenuChoice};
use selixyyap_gpui_kit::{Menu, MenuItem};
use selixyyap_gpui_session::Session;

use super::entry::entry;
use crate::common::menu::look::{BELL, Groups, Scope, groups, scope};

pub(super) fn offered(app: &Application, place: &str, scope: Scope) -> Vec<MenuChoice> {
    match scope {
        Scope::Header => app.header_choices(place),
        Scope::Person => app.person_choices(place),
        _ => app.menu_choices(place),
    }
}

pub(crate) fn build(
    menu: Menu,
    session: &Entity<Session>,
    place: &str,
    header: bool,
    cx: &App,
) -> (Menu, bool) {
    let scope = scope(&session.read(cx).app().state, place, header);
    assemble(menu, session, place, scope, groups(scope), cx)
}

pub(crate) fn person(menu: Menu, session: &Entity<Session>, user: &str, cx: &App) -> (Menu, bool) {
    assemble(
        menu,
        session,
        user,
        Scope::Person,
        groups(Scope::Person),
        cx,
    )
}

pub(crate) fn bell(menu: Menu, session: &Entity<Session>, room: &str, cx: &App) -> (Menu, bool) {
    assemble(menu, session, room, Scope::Channel, Some(BELL), cx)
}

fn assemble(
    mut menu: Menu,
    session: &Entity<Session>,
    place: &str,
    scope: Scope,
    layout: Option<Groups>,
    cx: &App,
) -> (Menu, bool) {
    let app = session.read(cx).app();
    let layout: Vec<Vec<MenuChoice>> = match layout {
        None => vec![app.header_choices(place)],
        Some(layout) => layout.iter().map(|group| group.to_vec()).collect(),
    };
    let listed = offered(app, place, scope);
    let mut shown = false;
    for group in layout {
        let items: Vec<MenuItem> = group
            .into_iter()
            .filter(|choice| {
                listed.contains(choice) || (*choice == MenuChoice::MarkRead && !app.state.preview)
            })
            .filter_map(|choice| entry(session, app, place, scope, choice))
            .collect();
        if items.is_empty() {
            continue;
        }
        if shown {
            menu = menu.separator();
        }
        shown = true;
        menu = items.into_iter().fold(menu, Menu::item);
    }
    (menu, shown)
}
