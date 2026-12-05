// Le parcours des salons d'un serveur, bornes des épinglés et en-têtes à leur
// place, et ce qu'une catégorie repliée montre quand même.

use selixyyap_core::{application::AppState, chat::ChatRoom};

use super::headings::Headings;
use crate::sidebar::call_room;

pub enum Step<'a> {
    Pinned,
    PinnedEnd,
    Heading { name: &'a str, fold: &'a str },
    Room { room: &'a ChatRoom, pinned: bool },
}

pub fn server_walk<'a>(listed: &[&'a ChatRoom], pinned: usize) -> Vec<Step<'a>> {
    let mut headings = Headings::default();
    let mut steps = Vec::with_capacity(listed.len());
    for (index, &room) in listed.iter().enumerate() {
        if pinned > 0 && index == 0 {
            steps.push(Step::Pinned);
        }
        if pinned > 0 && index == pinned {
            steps.push(Step::PinnedEnd);
        }
        let free = index >= pinned;
        if free && let Some((name, fold)) = headings.before(room) {
            steps.push(Step::Heading { name, fold });
        }
        steps.push(Step::Room {
            room,
            pinned: !free,
        });
    }
    steps
}

pub fn shown_folded(state: &AppState, room: &ChatRoom) -> bool {
    state.selected.as_ref() == Some(&room.id)
        || room.unread > 0
        || !room.people.is_empty()
        || call_room(state) == Some(room.id.as_str())
}
