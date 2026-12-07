// The second menu of a person's conversation: the servers they can be invited to.
use gpui::{Entity, SharedString};
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;

use crate::common::menu::items::send;

fn person_of(app: &Application, place: &str) -> Option<String> {
    let room = app.state.rooms.iter().find(|room| room.id == place);
    room.and_then(|room| room.person.clone())
}

pub(in crate::common::menu::items) fn invitable(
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
