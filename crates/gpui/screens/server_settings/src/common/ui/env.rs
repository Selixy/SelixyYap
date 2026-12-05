use gpui::{App, Entity, WeakEntity};
use selixyyap_chat::ChatContext;
use selixyyap_gpui_session::Session;

use crate::{
    common::{Handle, Ui},
    root::ServerSettings,
};

#[derive(Clone)]
pub(crate) struct Env {
    session: Entity<Session>,
    screen: WeakEntity<ServerSettings>,
    chat: ChatContext,
}

impl Env {
    pub fn of(ui: Ui<'_>) -> Self {
        Self {
            session: ui.handle.session().clone(),
            screen: ui.handle.screen(),
            chat: ui.chat.clone(),
        }
    }

    pub fn session(&self) -> &Entity<Session> {
        &self.session
    }

    pub fn with<R>(&self, cx: &App, build: impl FnOnce(Ui<'_>) -> R) -> Option<R> {
        let screen = self.screen.upgrade()?;
        let handle = Handle::new(self.session.clone(), self.screen.clone());
        let app = self.session.read(cx).app();
        Some(build(Ui::new(
            screen.read(cx),
            app,
            &self.chat,
            &handle,
            cx,
        )))
    }
}
