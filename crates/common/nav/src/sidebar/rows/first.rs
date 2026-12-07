use selixyyap_core::chat::ChatRoom;

use super::{Step, server_walk};
use crate::sidebar::{RoomSign, room_sign};

pub fn first_text_room<'a>(listed: &[&'a ChatRoom], pinned: usize) -> Option<&'a str> {
    server_walk(listed, pinned)
        .into_iter()
        .find_map(|step| match step {
            Step::Room { room, .. } => {
                matches!(room_sign(room).0, RoomSign::Text).then_some(room.id.as_str())
            }
            _ => None,
        })
}
