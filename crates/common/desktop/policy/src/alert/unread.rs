use selixyyap_core::application::AppState;
use selixyyap_layout::Layout;

pub fn unread(state: &AppState, layout: &Layout) -> bool {
    !layout.prefs.disable_unread_badge
        && state
            .rooms
            .iter()
            .any(|room| room.mentions > 0 || (room.direct && !room.muted && room.unread > 0))
}
