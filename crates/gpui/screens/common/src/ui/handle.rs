use gpui::{App, ClickEvent, Context, Entity, WeakEntity, Window};
use selixyyap_core::application::Action;
use selixyyap_gpui_session::Session;

pub struct Handle<S> {
    session: Entity<Session>,
    screen: WeakEntity<S>,
}

impl<S: 'static> Handle<S> {
    pub fn new(session: Entity<Session>, screen: WeakEntity<S>) -> Self {
        Self { session, screen }
    }

    pub fn send(
        &self,
        action: impl Fn() -> Action + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let session = self.session.clone();
        move |_, _, cx| session.update(cx, |session, cx| session.dispatch(action(), cx))
    }

    pub fn act(
        &self,
        act: impl Fn(&mut S, &ClickEvent, &mut Context<'_, S>) + 'static,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let screen = self.screen.clone();
        move |event, _, cx| {
            screen
                .update(cx, |screen, cx| {
                    act(screen, event, cx);
                    cx.notify();
                })
                .ok();
        }
    }

    pub fn session(&self) -> &Entity<Session> {
        &self.session
    }

    pub fn screen(&self) -> WeakEntity<S> {
        self.screen.clone()
    }
}
