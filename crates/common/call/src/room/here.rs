use selixyyap_core::{
    application::AppState,
    network::Network,
    voice::{self, Phase},
};

pub fn voice_ready(voice: &voice::State) -> bool {
    matches!(voice.phase, Phase::Connected | Phase::Reconnecting)
}

pub fn voice_selected(state: &AppState) -> bool {
    state.selected.as_ref().is_some_and(|selected| {
        state
            .rooms
            .iter()
            .any(|room| &room.id == selected && room.voice && !room.direct)
    })
}

pub fn voice_panel(state: &AppState) -> bool {
    voice_selected(state) && !state.voice_chat
}

pub fn voice_here(state: &AppState) -> bool {
    state.voice.active() && state.voice.room.is_some() && state.voice.room == state.selected
}

pub fn can_share(state: &AppState) -> bool {
    let voice = &state.voice;
    !state.preview
        && voice.phase == Phase::Connected
        && voice
            .room
            .as_deref()
            .is_some_and(|room| Network::of(room) == Network::Discord)
}
