use selixyyap_core::{application::AppState, sounds::Sound};
use selixyyap_layout::Layout;

pub fn play(state: &AppState, layout: &Layout, sound: Sound) {
    selixyyap_call::play_sound(state, &layout.voice, layout.prefs.disable_all_sounds, sound);
}
