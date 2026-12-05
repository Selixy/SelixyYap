// What replaces or adds to a DM row's status line: a voice channel, or someone typing.

use super::*;

impl AppState {
    pub fn voice_place(&self, room: &ChatRoom) -> Option<&str> {
        let person = room.person.as_deref()?;
        self.voice_places.get(person).map(|name| &**name)
    }

    pub fn person_typing(&self, room: &ChatRoom) -> bool {
        self.typing.contains_key(&room.id)
    }
}
