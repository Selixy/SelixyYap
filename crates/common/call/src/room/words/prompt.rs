use selixyyap_core::{
    application::AppState,
    i18n::{self, tr},
    voice::Phase,
};

pub struct SwitchPrompt {
    pub text: String,
    pub joins: bool,
}

pub fn switch_prompt(state: &AppState, joins_muted: bool) -> Option<SwitchPrompt> {
    let id = state.switch_voice.as_ref()?;
    let voice = &state.voice;
    let room = state.rooms.iter().find(|room| &room.id == id);
    let target = room.map_or(tr("call.dm.the_other_channel"), |room| room.name.as_str());
    let muted = if joins_muted {
        tr("call.dm.you_ll_join_muted")
    } else {
        ""
    };
    let watch = state
        .pending_watch
        .as_ref()
        .filter(|(watched, _)| watched == id)
        .map(|(_, user)| {
            room.and_then(|room| room.people.iter().find(|person| &person.id == user))
                .map_or(tr("call.dm.someone"), |person| person.name.as_str())
        });
    let (text, joins) = match watch {
        Some(name) if !voice.active() => (
            i18n::fill(tr("call.dm.join_0_to_watch_1_s_stream"), &[&target, &name]),
            true,
        ),
        Some(name) => (
            i18n::fill(
                tr("call.dm.you_re_already_in_0_leave_it_and_join_1"),
                &[&voice.name, &target, &name, &muted],
            ),
            false,
        ),
        None => (
            i18n::fill(
                tr("call.dm.you_re_already_in_0_leave_it_and_join_1_2"),
                &[&voice.name, &target, &muted],
            ),
            false,
        ),
    };
    Some(SwitchPrompt { text, joins })
}

pub fn connection_words(state: &AppState) -> &'static str {
    match state.voice.phase {
        Phase::Disconnected => tr("call.dock.voice_disconnected"),
        Phase::Joining => tr("call.dock.joining_voice"),
        Phase::Connected if state.preview => tr("call.dock.preview_voice"),
        Phase::Connected => tr("call.dock.voice_connected"),
        Phase::Reconnecting => tr("call.dock.reconnecting_voice"),
        Phase::Leaving => tr("call.dock.leaving_voice"),
    }
}

pub fn channel_words(state: &AppState) -> String {
    let voice = &state.voice;
    let words = if state.preview {
        tr("call.dock.sample")
    } else if voice.end_to_end {
        tr("call.dock.end_to_end_encrypted")
    } else {
        tr("call.dock.secure_connection")
    };
    i18n::fill(words, &[&voice.name])
}

pub fn sharing_words(voice: &selixyyap_core::voice::State) -> String {
    let Some(sharing) = &voice.sharing else {
        return String::new();
    };
    let watchers = sharing.viewers.len();
    if sharing.phase != selixyyap_core::voice::SharePhase::Live {
        crate::share_status(voice).to_owned()
    } else if watchers > 0 {
        i18n::fill(
            tr("call.dock.streaming_to_0_1_watching"),
            &[&voice.name, &watchers],
        )
    } else {
        i18n::fill(tr("call.dock.streaming_to"), &[&voice.name])
    }
}
