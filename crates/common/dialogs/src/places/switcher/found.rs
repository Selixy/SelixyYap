use std::collections::HashMap;

use selixyyap_core::{
    application::{AppState, Place},
    chat::ChatRoom,
    i18n::tr,
};

use super::{Face, Found};

pub fn switcher_found<I>(state: &AppState, icon: impl Fn(&ChatRoom) -> I) -> Vec<Found<I>> {
    let servers: HashMap<&str, &str> = state
        .servers
        .iter()
        .flat_map(|server| {
            server
                .channels
                .iter()
                .map(|channel| (channel.as_str(), server.name.as_str()))
        })
        .collect();
    state
        .switcher_places()
        .iter()
        .map(|place| match place {
            Place::Room(room) => Found {
                id: room.id.clone(),
                name: room.name.clone(),
                place: if room.direct {
                    tr("common.direct_message").to_owned()
                } else {
                    servers.get(room.id.as_str()).map_or_else(
                        || tr("common.channel").to_owned(),
                        |name| (*name).to_owned(),
                    )
                },
                unread: room.unread > 0 && !room.muted,
                mentions: room.mentions,
                face: if room.direct {
                    Face::Avatar(room.avatar.clone())
                } else {
                    Face::Icon(icon(room))
                },
            },
            Place::Server(server) => Found {
                id: server.id.clone(),
                name: server.name.clone(),
                place: tr("switcher.server").to_owned(),
                unread: false,
                mentions: 0,
                face: Face::Server(server.icon.clone()),
            },
        })
        .collect()
}
