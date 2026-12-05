use gpui::Context;
use selixyyap_chat::ChatEvent;
use selixyyap_desktop_policy::{Routed, link_ready, route_link};

use crate::session::Session;

impl Session {
    pub fn link_ready(&self) -> bool {
        link_ready(self.state())
    }

    pub fn open_link(&mut self, link: &str, cx: &mut Context<'_, Self>) {
        match route_link(self.state(), link) {
            Some(Routed::Send(action)) => self.dispatch(action, cx),
            Some(Routed::Person(user)) => cx.emit(ChatEvent::Person(user)),
            None => tracing::info!("SelixyYap has no place for the link it was handed"),
        }
    }
}
