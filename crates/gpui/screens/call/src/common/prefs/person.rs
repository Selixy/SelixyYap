use gpui::{App, Entity};
use selixyyap_core::volume::{self, Kind};
use selixyyap_gpui_session::Session;
use selixyyap_layout::Voice;

use super::store::{Kept, keep};

pub(crate) fn set_person_volume(
    session: &Entity<Session>,
    (kind, person): (Kind, &str),
    slider: u32,
    done: bool,
    cx: &mut App,
) {
    let gain = selixyyap_call::person_gain(kind, slider);
    volume::set(kind, person, gain);
    if !done {
        return;
    }
    let stream = kind == Kind::Stream;
    let kept = (gain != kind.default_gain()).then_some(gain);
    let changes = &mut cx.default_global::<Kept>().volumes[usize::from(stream)];
    changes.insert(person.to_owned(), kept);
    let changes = changes.clone();
    let voice = &session.read(cx).layout().voice;
    let (mut all, key) = if stream {
        (voice.stream_volumes.clone(), "stream_volumes")
    } else {
        (voice.volumes.clone(), "volumes")
    };
    for (person, gain) in changes {
        match gain {
            Some(gain) => all.insert(person, gain),
            None => all.remove(&person),
        };
    }
    keep(session, key, all, cx);
}

pub(crate) fn set_person_muted(
    session: &Entity<Session>,
    (soundboard, person): (bool, &str),
    muted: bool,
    cx: &mut App,
) {
    if soundboard {
        volume::mute_soundboard(person, muted);
    } else {
        volume::mute(person, muted);
    }
    let changes = &mut cx.default_global::<Kept>().muted[usize::from(soundboard)];
    changes.insert(person.to_owned(), muted);
    let changes = changes.clone();
    let voice = &session.read(cx).layout().voice;
    let (mut all, key) = if soundboard {
        let kept = voice.soundboard_muted_people.clone();
        (kept, "soundboard_muted_people")
    } else {
        (voice.muted_people.clone(), "muted_people")
    };
    for (person, muted) in changes {
        if muted {
            all.insert(person);
        } else {
            all.remove(&person);
        }
    }
    keep(session, key, all, cx);
}

pub(crate) fn device_volume(input: bool) -> u32 {
    let gain = if input {
        volume::microphone()
    } else {
        volume::speakers()
    };
    volume::to_slider(gain).round() as u32
}

pub(crate) fn set_device_volume(
    session: &Entity<Session>,
    input: bool,
    value: u32,
    done: bool,
    cx: &App,
) {
    let value = value.min(selixyyap_call::MOST_VOLUME) as u8;
    let other = device_volume(!input) as u8;
    let (microphone, speaker) = if input {
        (value, other)
    } else {
        (other, value)
    };
    let voice = Voice {
        microphone_volume: Some(microphone),
        speaker_volume: Some(speaker),
        ..Voice::default()
    };
    voice.play_volumes();
    if done {
        let key = if input {
            "microphone_volume"
        } else {
            "speaker_volume"
        };
        keep(session, key, value, cx);
    }
}
