use selixyyap_core::{
    application::{AppState, Navigation},
    chat::ChatRoom,
};
use selixyyap_nav::{first_text_room, order_server};

pub(super) fn guild_name(state: &AppState, room: &ChatRoom) -> Option<String> {
    if !state.history_start || room.direct || room.parent.is_some() {
        return None;
    }
    let Navigation::Server(id) = &state.navigation else {
        return None;
    };
    let server = state.servers.iter().find(|known| &known.id == id)?;
    let mut listed: Vec<_> = state.rooms_in_scope(false).collect();
    let pinned = order_server(&mut listed, server);
    (first_text_room(&listed, pinned) == Some(room.id.as_str())).then(|| server.name.clone())
}
