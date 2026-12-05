use gpui::{Context, Entity, Focusable, Window};
use selixyyap_gpui_session::Session;

use super::{Dialog, focus::Hold};

pub(crate) struct Host<D: Dialog> {
    pub(crate) session: Entity<Session>,
    pub(super) shown: Option<(D::Key, D)>,
    pub(super) hold: Hold,
}

impl<D: Dialog> Host<D> {
    pub(crate) fn new(
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) -> Self {
        cx.observe_in(&session, window, |host, _, window, cx| {
            host.follow(window, cx);
        })
        .detach();
        let mut host = Self {
            session,
            shown: None,
            hold: Hold::new(cx),
        };
        host.follow(window, cx);
        host
    }

    pub(crate) fn refocus(&self, window: &mut Window) {
        window.focus(self.hold.handle());
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let key = D::key(self.session.read(cx).app());
        if key.as_ref() == self.shown.as_ref().map(|(shown, _)| shown) {
            if key.is_some() {
                cx.notify();
            }
            return;
        }
        match key {
            Some(key) => {
                let session = self.session.clone();
                let dialog = D::open(&session, window, cx);
                let field = dialog.input().map(|input| input.focus_handle(cx));
                self.hold.take(field, window, cx);
                self.shown = Some((key, dialog));
            }
            None => {
                self.hold.release(window, cx);
                self.shown = None;
            }
        }
        cx.notify();
    }
}
