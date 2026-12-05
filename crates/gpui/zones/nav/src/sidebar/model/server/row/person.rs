use selixyyap_call::speaking;
use selixyyap_core::{application::AppState, chat::ChatRoom};
use selixyyap_nav::voice_people;

use crate::sidebar::model::{Line, Person};

pub(crate) fn people(state: &AppState, room: &ChatRoom) -> Vec<Line> {
    if !room.voice {
        return Vec::new();
    }
    voice_people(state, &room.id, &room.people)
        .into_iter()
        .map(|(live, person)| {
            let live = live.and_then(|index| state.voice.participants.get(index));
            let local = live.is_some_and(|live| live.local)
                || state.discord_user.as_ref() == Some(&person.id);
            Line::Person(Box::new(Person {
                room: room.id.clone(),
                id: person.id.clone(),
                name: person.name.clone().into(),
                avatar: person.avatar.clone(),
                muted: person.muted || person.server_muted,
                deafened: person.deafened || person.server_deafened,
                video: person.video,
                streaming: person.streaming,
                speaking: live.is_some_and(speaking),
                watchable: person.streaming && !local,
            }))
        })
        .collect()
}
