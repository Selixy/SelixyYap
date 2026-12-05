use gpui::{AppContext, Context, Entity, Window};
use selixyyap_gpui_session::Session;
use selixyyap_gpui_signin::{SignIn, signed_in};

use super::{Shell, workspace::Workspace};

pub(super) enum Screen {
    SignedOut(Entity<SignIn>),
    SignedIn(Box<Workspace>),
}

impl Screen {
    pub(super) fn of(
        session: &Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Shell>,
    ) -> Self {
        let session = session.clone();
        if signed_in(session.read(cx).state()) {
            Self::SignedIn(Box::new(Workspace::new(session, window, cx)))
        } else {
            Self::SignedOut(cx.new(|cx| SignIn::new(session, window, cx)))
        }
    }
}

impl Shell {
    pub(super) fn follow_account(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let state = self.session.read(cx).state();
        let (now, adding) = (signed_in(state), state.adding_account);
        if now != matches!(self.screen, Screen::SignedIn(_)) {
            self.screen = Screen::of(&self.session, window, cx);
            cx.notify();
        }
        if (now && adding) != self.adding.is_some() {
            let session = self.session.clone();
            self.adding = (now && adding).then(|| cx.new(|cx| SignIn::new(session, window, cx)));
            cx.notify();
        }
    }

    pub(super) fn follow_focus(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let focused = window.is_window_active();
        self.session
            .update(cx, |session, cx| session.set_focused(focused, cx));
    }
}
