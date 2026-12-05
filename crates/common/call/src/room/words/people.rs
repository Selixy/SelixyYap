use selixyyap_core::{
    application::AppState,
    chat::VoicePerson,
    i18n::{self, tr},
};

use crate::{dm_call, voice_here};

pub fn who_is_here(people: &[VoicePerson]) -> String {
    let names: Vec<&str> = people.iter().map(|person| person.name.as_str()).collect();
    match names.as_slice() {
        [one] => i18n::fill(tr("call.is"), &[&one]),
        [first, second] => i18n::fill(tr("call.0_and_1_are"), &[&first, &second]),
        [first, second, third] => i18n::fill(tr("call.0_1_and_2_are"), &[&first, &second, &third]),
        [first, second, rest @ ..] => i18n::fill(
            tr("call.0_1_and_2_others_are"),
            &[&first, &second, &rest.len()],
        ),
        [] => String::new(),
    }
}

pub fn voice_description(state: &AppState, joins_muted: bool) -> String {
    let voice = &state.voice;
    let room = state.selected_room();
    let present = room.map_or(&[][..], |room| room.people.as_slice());
    if room.is_some_and(|room| room.locked) {
        return tr("call.your_roles_on_this_discord_server_don_t").into();
    }
    if let Some(room) = dm_call(state).filter(|_| voice_here(state)) {
        let ringing: Vec<&str> = room
            .ringing
            .iter()
            .map(|person| person.name.as_str())
            .collect();
        return if !ringing.is_empty() {
            i18n::fill(tr("call.calling"), &[&ringing.join(", ")])
        } else if voice.participants.len() == 1 {
            tr("call.nobody_else_is_in_the_call_yet").into()
        } else {
            tr("call.the_call_stays_connected_while_you_brows").into()
        };
    }
    if voice_here(state) {
        return if voice.participants.len() == 1 {
            tr("call.you_re_here_alone_stay_as_long_as_you_li").into()
        } else {
            tr("call.voice_stays_connected_while_you_browse_o").into()
        };
    }
    let join = if joins_muted {
        tr("call.join_muted_and_hang_out")
    } else {
        tr("call.join_and_hang_out")
    };
    if present.is_empty() {
        i18n::fill(tr("call.the_channel_stays_here_when_empty"), &[&join])
    } else {
        i18n::fill(tr("call.0_here_1"), &[&who_is_here(present), &join])
    }
}
