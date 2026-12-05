use std::sync::Arc;

use selixyyap_core::{application::AppState, chat::ChatRoom};

use crate::voice_here;

const CALL_LEAST: f32 = 260.0;
const INVITE: f32 = 210.0;
const SHARE: f32 = 0.8;
const SHARE_FOCUSED: f32 = 1.8;

pub fn dm_call(state: &AppState) -> Option<&ChatRoom> {
    state
        .selected_room()
        .filter(|room| room.direct && room.capabilities.dm_calls)
}

pub fn dm_call_shown(state: &AppState) -> Option<&ChatRoom> {
    dm_call(state).filter(|room| voice_here(state) || !room.people.is_empty() || room.incoming)
}

pub fn panel_height(room: f32, focused: bool, here: bool) -> f32 {
    if !here {
        return INVITE;
    }
    let share = if focused { SHARE_FOCUSED } else { SHARE };
    (room * share / (1.0 + share)).max(CALL_LEAST)
}

pub fn ringing(state: &AppState) -> impl Iterator<Item = &ChatRoom> {
    let voice = &state.voice;
    state
        .rooms
        .iter()
        .map(Arc::as_ref)
        .filter(|room| room.incoming && !(voice.active() && voice.room.as_ref() == Some(&room.id)))
}
