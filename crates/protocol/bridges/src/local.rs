use super::{
    actor::Bridges,
    translate::LOCAL,
    wire::Message,
};
use selixyyap_model::chat::Event;

impl Bridges {
    pub(super) fn show_local(&mut self, room: &str, body: &str) -> Option<String> {
        if body.trim().is_empty() {
            return None;
        }
        let open = self.open.as_mut().filter(|open| open.room == room)?;
        self.locals += 1;
        let id = format!("{LOCAL}{}", self.locals);
        let wire = Message {
            id: id.clone(),
            chat: room.to_owned(),
            sender: open.view.me.clone().unwrap_or_default(),
            mine: true,
            text: super::outgoing::readable(body),
            time: (selixyyap_i18n::clock::now_ms() / 1000) as i64,
            ..Message::default()
        };
        open.upsert(&wire);
        let messages = open.items();
        self.emit(Event::Timeline { room: room.to_owned(), messages });
        Some(id)
    }
}
