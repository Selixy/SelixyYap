use selixyyap_core::chat::ChatRoom;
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
