// Les marques d'une tuile : choisie, non lue, ses mentions.

use std::{collections::HashMap, sync::Arc};

use selixyyap_core::{
    application::{AppState, Navigation},
    chat::{ChatRoom, ChatServer},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub selected: bool,
    pub unread: bool,
    pub mentions: u64,
}

impl Marks {
    pub fn count(&mut self, server: &ChatServer, room: &ChatRoom) {
        let quiet = server.muted || room.unlisted || (server.discord && room.voice);
        self.unread |= room.mentions > 0 || (room.unread > 0 && !quiet);
        self.mentions += room.mentions;
    }

    pub fn merged(self, other: Self) -> Self {
        Self {
            selected: self.selected || other.selected,
            unread: self.unread || other.unread,
            mentions: self.mentions + other.mentions,
        }
    }
}

pub fn server_selected(state: &AppState, server: &ChatServer) -> bool {
    matches!(&state.navigation, Navigation::Server(id) if *id == server.id)
}

pub fn counted_rooms<'a>(
    state: &'a AppState,
    rooms: &HashMap<&str, &'a Arc<ChatRoom>>,
    server: &'a ChatServer,
) -> impl Iterator<Item = &'a Arc<ChatRoom>> {
    server
        .channels
        .iter()
        .filter_map(|channel| rooms.get(channel.as_str()).copied())
        .filter(|room| !room.direct && !server.silent && !state.room_archived(room))
}

pub fn server_marks<'a>(
    state: &'a AppState,
    rooms: &HashMap<&str, &'a Arc<ChatRoom>>,
    server: &'a ChatServer,
) -> Marks {
    let mut marks = Marks {
        selected: server_selected(state, server),
        ..Marks::default()
    };
    for room in counted_rooms(state, rooms, server) {
        marks.count(server, room);
    }
    marks
}
