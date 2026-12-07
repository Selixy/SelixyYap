use std::{collections::HashMap, sync::Arc};

use selixyyap_core::chat::{ChatRoom, ChatServer};

use super::{Activity, Preview};

pub(super) fn server_activity(
    rooms: &HashMap<&str, &Arc<ChatRoom>>,
    server: &ChatServer,
) -> Activity {
    let mut activity = Activity::default();
    let heard = server
        .channels
        .iter()
        .filter_map(|id| rooms.get(id.as_str()))
        .filter(|room| room.voice && !room.muted);
    for person in heard.flat_map(|room| &room.people) {
        let face = Preview {
            name: person.name.clone().into(),
            icon: person.avatar.clone(),
        };
        if person.streaming {
            activity.stream.push(face);
        } else {
            activity.voice.push(face);
        }
    }
    activity
}
