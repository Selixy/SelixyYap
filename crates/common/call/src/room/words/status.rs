use selixyyap_core::{
    i18n::{self, tr},
    voice::{self, Participant, SharePhase},
};

pub fn speaking(person: &Participant) -> bool {
    person.speaking && !person.muted && person.connected
}

pub fn status(person: &Participant) -> &str {
    if let Some(problem) = &person.problem {
        problem
    } else if !person.connected {
        tr("call.layout.connection_lost")
    } else if person.deafened {
        tr("call.layout.deafened")
    } else if person.muted {
        tr("call.layout.muted")
    } else if person.speaking {
        tr("call.layout.speaking")
    } else {
        tr("call.layout.listening")
    }
}

pub fn share_status(voice: &voice::State) -> &'static str {
    match voice.sharing.as_ref().map(|sharing| sharing.phase) {
        Some(SharePhase::Choosing) => tr("call.layout.choose_what_to_share"),
        Some(SharePhase::Starting) => tr("call.layout.starting_your_stream"),
        Some(SharePhase::Live) => tr("call.layout.live"),
        None => "",
    }
}

pub fn watch_status(voice: &voice::State) -> String {
    let Some(watching) = &voice.watching else {
        return String::new();
    };
    if watching.frames.is_none() {
        i18n::fill(tr("call.connecting_to_s_stream"), &[&watching.name])
    } else {
        i18n::fill(tr("call.waiting_for_s_picture"), &[&watching.name])
    }
}

pub fn soundboard_note(voice: &voice::State) -> Option<&'static str> {
    let server_muted = voice
        .participants
        .iter()
        .any(|person| person.local && person.server_muted);
    if voice.deafened {
        Some(tr("call.soundboard.soundboard_disabled_when_deafened"))
    } else if server_muted {
        Some(tr("call.soundboard.soundboard_disabled_when_server_muted"))
    } else {
        None
    }
}
