use selixyyap_core::{application::AppState, ring::Ringer};
use selixyyap_layout::Layout;

pub fn ring_silenced(layout: &Layout) -> bool {
    layout.prefs.disable_all_sounds || !layout.prefs.ring_sound.unwrap_or(true)
}

pub fn ring(ringer: &mut Option<Ringer>, state: &AppState, layout: &Layout) {
    selixyyap_call::follow_ring(ringer, state, ring_silenced(layout));
}
