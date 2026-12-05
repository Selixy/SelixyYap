use gpui::{App, Context, Entity};
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_session::Session;
use selixyyap_suggest::Dispatcher;

pub(crate) struct Live<'a, 'b> {
    session: &'a mut Session,
    cx: &'a mut Context<'b, Session>,
}

impl Dispatcher for Live<'_, '_> {
    fn app(&self) -> &Application {
        self.session.app()
    }

    fn send(&mut self, action: Action) {
        self.session.dispatch(action, self.cx);
    }
}

pub(crate) fn live<R>(
    session: &Entity<Session>,
    cx: &mut App,
    run: impl FnOnce(&mut Live<'_, '_>) -> R,
) -> R {
    session.update(cx, |session, cx| run(&mut Live { session, cx }))
}

pub(crate) fn drawn(_emoji: &str) -> bool {
    true
}
