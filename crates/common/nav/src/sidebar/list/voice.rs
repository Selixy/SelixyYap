// Le salon de l'appel en cours, et les gens d'un salon vocal dans l'ordre de
// l'appel quand ce compte y est.

use selixyyap_core::{application::AppState, chat::VoicePerson};

pub fn call_room(state: &AppState) -> Option<&str> {
    state
        .voice
        .active()
        .then_some(state.voice.room.as_deref())
        .flatten()
}

pub fn voice_people<'a>(
    state: &AppState,
    room: &str,
    people: &'a [VoicePerson],
) -> Vec<(Option<usize>, &'a VoicePerson)> {
    let call = call_room(state) == Some(room);
    let live = |person: &VoicePerson| {
        state
            .voice
            .participants
            .iter()
            .position(|live| live.person == person.id || live.id == person.id)
    };
    let mut listed: Vec<_> = people
        .iter()
        .map(|person| (call.then(|| live(person)).flatten(), person))
        .collect();
    if call {
        listed.sort_by_key(|(live, _)| live.unwrap_or(usize::MAX));
    }
    listed
}
