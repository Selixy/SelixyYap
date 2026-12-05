use gpui::Context;
use selixyyap_core::application::Action;
use selixyyap_desktop_policy::{ring, starts_in_tray};

use super::Desktop;
use crate::window::{create, raise};

impl Desktop {
    pub(super) fn begin(
        &mut self,
        background: bool,
        tray: Option<bool>,
        cx: &mut Context<'_, Self>,
    ) {
        if starts_in_tray(background, tray) {
            tracing::info!("started in the tray");
            cx.keep_running_without_windows(true);
            self.session.update(cx, |session, cx| {
                session.dispatch(Action::WindowFocused(false), cx);
            });
            self.release_later(cx);
        } else {
            self.show(None, cx);
        }
        self.follow(cx);
    }

    pub(in crate::system) fn show(&mut self, token: Option<&str>, cx: &mut Context<'_, Self>) {
        if let Some(window) = self.window
            && raise(window.into(), token, cx)
        {
            return;
        }
        match create(&self.session, cx) {
            Ok(window) => {
                self.window = Some(window);
                raise(window.into(), token, cx);
                self.open_pending(cx);
            }
            Err(error) => tracing::warn!(%error, "could not open the window"),
        }
    }

    pub(super) fn open_pending(&mut self, cx: &mut Context<'_, Self>) {
        if self.window.is_none() || !self.session.read(cx).link_ready() {
            return;
        }
        if let Some(link) = self.pending_link.take() {
            self.session
                .update(cx, |session, cx| session.open_link(&link, cx));
        }
    }

    pub(in crate::system) fn follow(&mut self, cx: &mut Context<'_, Self>) {
        self.follow_tray(cx);
        let session = self.session.read(cx);
        if self.window.is_some() {
            self.ringer = None;
        } else {
            ring(&mut self.ringer, session.state(), session.layout());
        }
        self.open_pending(cx);
        self.follow_keys(cx);
    }
}
