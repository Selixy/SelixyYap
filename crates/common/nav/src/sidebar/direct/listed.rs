// Les messages privés que la liste montre, dans son ordre.

use selixyyap_core::{
    chat::{ChatRoom, sort_dms},
    discord,
};

fn listed(room: &ChatRoom) -> bool {
    !room.request && room.category != discord::REQUESTS && room.category != discord::SPAM
}

pub fn list_directs(rooms: &mut Vec<&ChatRoom>, pinned: &[String]) {
    rooms.retain(|room| listed(room));
    sort_dms(rooms, pinned);
}
