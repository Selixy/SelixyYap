use std::time::Instant;

use selixyyap_core::voice;

use crate::voice_ready;

pub type Since = Option<(String, Instant)>;

pub fn time_call(since: &mut Since, voice: &voice::State) {
    let timed = voice_ready(voice).then(|| voice.room.clone()).flatten();
    let same = match (&since, &timed) {
        (Some((room, _)), Some(timed)) => room == timed,
        (None, None) => true,
        _ => false,
    };
    if !same {
        *since = timed.map(|room| (room, Instant::now()));
    }
}
