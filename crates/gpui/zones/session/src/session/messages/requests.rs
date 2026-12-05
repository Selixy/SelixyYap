use gpui::{Context, EventEmitter};

use crate::session::Session;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    UserSettings,
}

impl EventEmitter<Request> for Session {}

impl Session {
    pub fn ask(&mut self, request: Request, cx: &mut Context<'_, Self>) {
        cx.emit(request);
    }
}
