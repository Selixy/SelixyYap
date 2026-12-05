// L'ordre des salons d'un serveur : les épinglés d'abord, les groupes dans
// l'ordre que leur messagerie donne.

use selixyyap_core::chat::{ChatRoom, ChatServer};

fn pinned_first(listed: &mut [&ChatRoom], pinned: &[String]) -> usize {
    if pinned.is_empty() {
        return 0;
    }
    let pinned_at = |room: &ChatRoom| {
        pinned
            .iter()
            .position(|id| *id == room.id || room.parent.as_ref() == Some(id))
    };
    listed.sort_by_key(|room| pinned_at(room).unwrap_or(usize::MAX));
    listed
        .iter()
        .take_while(|room| pinned_at(room).is_some())
        .count()
}

pub fn order_server(listed: &mut [&ChatRoom], server: &ChatServer) -> usize {
    let pinned = pinned_first(listed, &server.pinned);
    if server.is_group() {
        listed.sort_by_key(|room| (room.group.position == 0, room.group.position));
    }
    pinned
}
