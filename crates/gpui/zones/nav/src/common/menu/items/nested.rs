// The second menus: how long to mute, which messages notify, which server to invite to.
use gpui::SharedString;
use selixyyap_core::{
    application::{Action, Application},
    chat::MemberChange,
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;

use super::click::{Make, changing, send};
use crate::common::menu::look::Choice;
use gpui::Entity;

pub(super) fn submenu(
    id: &str,
    rows: Vec<Choice>,
    session: &Entity<Session>,
    place: &str,
    make: Make,
) -> Vec<MenuItem> {
    rows.into_iter()
        .enumerate()
        .map(|(index, row)| {
            let mut item = MenuItem::new(
                SharedString::from(format!("{id}-{index}")),
                SharedString::from(row.label),
            )
            .on_click(changing(session, place, row.change, make));
            if let Some(detail) = row.detail {
                item = item.sublabel(SharedString::from(detail));
            }
            if row.current {
                item = item.current(true);
            }
            item
        })
        .collect()
}

pub(super) fn person_of(app: &Application, place: &str) -> Option<String> {
    let room = app.state.rooms.iter().find(|room| room.id == place);
    room.and_then(|room| room.person.clone())
}

pub(super) fn invitable(
    id: &str,
    session: &Entity<Session>,
    app: &Application,
    place: &str,
) -> Vec<MenuItem> {
    let Some(user) = person_of(app, place) else {
        return Vec::new();
    };
    app.invite_servers(&user)
        .into_iter()
        .enumerate()
        .map(|(index, server)| {
            let (user, server_id) = (user.clone(), server.id.clone());
            MenuItem::new(
                SharedString::from(format!("{id}-{index}")),
                SharedString::from(server.name.clone()),
            )
            .on_click(send(session, move || Action::InviteToServer {
                user: user.clone(),
                server: server_id.clone(),
            }))
        })
        .collect()
}

pub(super) fn roles(
    id: &str,
    session: &Entity<Session>,
    app: &Application,
    user: &str,
) -> Vec<MenuItem> {
    let Some(server) = app.state.selected.clone() else {
        return Vec::new();
    };
    app.role_choices(&server, user)
        .into_iter()
        .filter(|choice| choice.grantable || choice.held)
        .enumerate()
        .map(|(index, choice)| {
            let (server, user, role, add) = (
                server.clone(),
                user.to_owned(),
                choice.role.id.clone(),
                !choice.held,
            );
            MenuItem::new(
                SharedString::from(format!("{id}-{index}")),
                SharedString::from(choice.role.name.clone()),
            )
            .checked(choice.held)
            .disabled(!choice.grantable)
            .on_click(send(session, move || Action::ChangeMember {
                place: server.clone(),
                user: user.clone(),
                change: MemberChange::Role {
                    role: role.clone(),
                    add,
                },
            }))
        })
        .collect()
}
