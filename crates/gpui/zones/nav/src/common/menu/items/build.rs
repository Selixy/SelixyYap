// The menu's groups of entries, in the order Discord's client uses.
use gpui::{App, Entity, Styled, px};
use selixyyap_core::application::{Application, MenuChoice};
use selixyyap_gpui_kit::{Menu, MenuItem, metrics};
use selixyyap_gpui_session::Session;

use super::{entry::entry, nested::radios};
use crate::common::menu::{
    MENU_ID,
    act::Folding,
    look::{BELL, Plan, Scope, levels, scope},
};

const IN_DIRECT: &[MenuChoice] = &[MenuChoice::Mute, MenuChoice::Unmute];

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
    folding: Option<&Folding>,
    cx: &App,
) -> (Menu, bool) {
    let scope = scope(&session.read(cx).app().state, place, header);
    let plan = Plan {
        folding,
        ..Plan::of(scope)
    };
    assemble(menu, session, place, plan, cx)
}

pub(crate) fn person(menu: Menu, session: &Entity<Session>, user: &str, cx: &App) -> (Menu, bool) {
    let state = &session.read(cx).app().state;
    let direct = state
        .selected_room()
        .filter(|room| room.direct && room.person.as_deref() == Some(user))
        .map(|room| room.id.clone());
    if let Some(room) = direct {
        let plan = Plan {
            skip: IN_DIRECT,
            ..Plan::of(Scope::Direct)
        };
        return assemble(menu, session, &room, plan, cx);
    }
    assemble(menu, session, user, Plan::of(Scope::Person), cx)
}

pub(crate) fn bell(menu: Menu, session: &Entity<Session>, room: &str, cx: &App) -> (Menu, bool) {
    let plan = Plan {
        layout: BELL,
        ..Plan::of(Scope::Channel)
    };
    let (mut menu, shown) = assemble(menu, session, room, plan, cx);
    let app = session.read(cx).app();
    if !offered(app, room, Scope::Channel).contains(&MenuChoice::ChannelNotifications) {
        return (menu, shown);
    }
    if shown {
        menu = menu.separator();
    }
    let id = format!("{MENU_ID}-bell-levels");
    let rows = radios(&id, levels(app, room, Scope::Channel), session, room);
    let menu = rows.into_iter().fold(menu, Menu::item);
    (menu.w(px(metrics::BELL_MENU_WIDTH)), true)
}

fn assemble(
    mut menu: Menu,
    session: &Entity<Session>,
    place: &str,
    plan: Plan<'_>,
    cx: &App,
) -> (Menu, bool) {
    let app = session.read(cx).app();
    let (scope, folding) = (plan.scope, plan.folding);
    let listed = offered(app, place, scope);
    let mut shown = false;
    for group in plan.layout {
        let items: Vec<MenuItem> = group
            .iter()
            .copied()
            .filter(|choice| !plan.skip.contains(choice))
            .filter(|choice| {
                listed.contains(choice)
                    || (*choice == MenuChoice::MarkRead && !app.state.preview)
                    || (*choice == MenuChoice::MoveRailTile && app.server_moves(place).is_some())
                    || Folding::offers(folding, *choice)
            })
            .filter_map(|choice| {
                let item = entry(session, app, place, scope, choice)?;
                Some(Folding::wire(folding, item, choice))
            })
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
