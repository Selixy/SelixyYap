// The second menu of a member: their roles, each after the round of its colour.
use gpui::{Entity, SharedString};
use selixyyap_core::{
    application::{Action, Application, RoleChoice},
    chat::{MemberChange, Permission},
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;

use super::dot::role_dot;
use crate::common::menu::items::send;

fn shown_roles(app: &Application, user: &str) -> Option<(String, Vec<RoleChoice>)> {
    let server = app.state.selected.clone()?;
    let shown = app
        .role_choices(&server, user)
        .into_iter()
        .filter(|choice| choice.grantable || choice.held)
        .collect();
    Some((server, shown))
}

pub(in crate::common::menu::items) fn role_count(app: &Application, user: &str) -> usize {
    shown_roles(app, user).map_or(0, |(_, shown)| shown.len())
}

pub(in crate::common::menu::items) fn roles(
    id: &str,
    session: &Entity<Session>,
    app: &Application,
    user: &str,
) -> Vec<MenuItem> {
    let Some((server, shown)) = shown_roles(app, user) else {
        return Vec::new();
    };
    let manage = app.may_in_server(&server, Permission::ManageRoles);
    shown
        .into_iter()
        .enumerate()
        .map(|(index, choice)| {
            let item = MenuItem::new(
                SharedString::from(format!("{id}-{index}")),
                SharedString::from(choice.role.name.clone()),
            )
            .leading(role_dot(choice.role.color));
            if !manage {
                return item;
            }
            let (server, user, role, add) = (
                server.clone(),
                user.to_owned(),
                choice.role.id.clone(),
                !choice.held,
            );
            item.checked(choice.held)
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
