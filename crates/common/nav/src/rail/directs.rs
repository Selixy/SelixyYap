// Les messages privés au-dessus des serveurs, et les marques de leur accueil.

use std::{collections::HashMap, sync::Arc};

use selixyyap_core::{
    application::{AppState, DmScreen, Navigation},
    chat::ChatRoom,
    discord,
};

use super::Marks;

pub fn rooms_by_id(state: &AppState) -> HashMap<&str, &Arc<ChatRoom>> {
    state
        .rooms
        .iter()
        .map(|room| (room.id.as_str(), room))
        .collect()
}

fn directs(state: &AppState) -> impl Iterator<Item = &Arc<ChatRoom>> {
    state
        .rooms
        .iter()
        .filter(|room| room.direct && !state.room_archived(room))
}

pub fn waiting_directs(state: &AppState) -> impl Iterator<Item = &Arc<ChatRoom>> {
    directs(state).filter(|room| {
        !room.request && room.category != discord::SPAM && (room.unread > 0 || room.mentions > 0)
    })
}

pub fn direct_waiting(room: &ChatRoom) -> u64 {
    room.mentions.max(room.unread)
}

pub fn home_marks(state: &AppState) -> Marks {
    let incoming = state
        .friend_requests
        .iter()
        .filter(|request| request.incoming && !request.spam)
        .count() as u64;
    Marks {
        selected: state.navigation == Navigation::DirectMessages
            && state.dm_screen != Some(DmScreen::Archives),
        unread: directs(state).any(|room| room.unread > 0),
        mentions: directs(state).map(|room| room.mentions).sum::<u64>() + incoming,
    }
}
