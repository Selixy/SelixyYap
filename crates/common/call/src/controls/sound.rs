use selixyyap_core::{
    application::AppState,
    noise::Suppressor,
    ring::{Ringer, Tone},
    sounds::{self, Sound},
};
use selixyyap_layout::Voice;

use crate::ringing;

pub fn wants_ring(state: &AppState, silent: bool) -> bool {
    !silent && !state.do_not_disturb() && ringing(state).next().is_some()
}

pub fn follow_ring(ringer: &mut Option<Ringer>, state: &AppState, silent: bool) {
    if !wants_ring(state, silent) {
        *ringer = None;
    } else if ringer.is_none() {
        *ringer = Ringer::start(Tone::Incoming, state.voice.speaker.as_deref())
            .inspect_err(|error| tracing::warn!(%error, "could not ring"))
            .ok();
    }
}

pub fn play_sound(state: &AppState, voice: &Voice, silent: bool, sound: Sound) {
    let call = &state.voice;
    if silent
        || (call.active() && call.deafened && !matches!(sound, Sound::Deafen | Sound::Undeafen))
    {
        return;
    }
    sounds::play(
        voice.sound_set,
        sound,
        voice.sound_gain(sound),
        call.speaker.as_deref(),
    );
}

pub fn toggled_noise(current: Suppressor, last: Suppressor) -> Suppressor {
    if current == Suppressor::Off {
        last
    } else {
        Suppressor::Off
    }
}
