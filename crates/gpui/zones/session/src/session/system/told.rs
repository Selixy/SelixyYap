use gpui::{Context, EventEmitter};
use selixyyap_core::{chat::Alert, sounds::Sound};

use crate::session::Session;

#[derive(Clone)]
pub enum SystemEvent {
    Sound(Sound),
    Alert(Box<Alert>),
    CopiedPicture(Vec<u8>),
}

impl EventEmitter<SystemEvent> for Session {}

impl Session {
    pub(crate) fn tell_system(&mut self, cx: &mut Context<'_, Self>) {
        for sound in self.client.take_sounds() {
            cx.emit(SystemEvent::Sound(sound));
        }
        for alert in self.client.take_alerts() {
            cx.emit(SystemEvent::Alert(Box::new(alert)));
        }
        if let Some(picture) = self.client.take_copied_picture() {
            cx.emit(SystemEvent::CopiedPicture(picture));
        }
    }
}
