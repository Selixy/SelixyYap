use selixyyap_core::{application::AppState, chat::ChatRoom};
use selixyyap_gpui_kit::Icon;

pub(crate) fn room_icon(room: &ChatRoom) -> Icon {
    if room.locked {
        Icon::Lock
    } else if room.parent.is_some() {
        Icon::Thread
    } else if room.voice {
        Icon::Volume2
    } else {
        Icon::Hash
    }
}

pub(crate) fn editing(state: &AppState) -> bool {
    state
        .edit()
        .is_some_and(|edit| Some(&edit.room) == state.selected.as_ref())
}
