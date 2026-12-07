use gpui::{Context, Entity, Window};
use selixyyap_core::{application::Action, chat::VideoCommand};
use selixyyap_gpui_session::Session;

use super::{Kind, Viewer};

impl Viewer {
    pub(super) fn leave(&mut self, next: Option<Kind>, cx: &mut Context<'_, Self>) {
        let Some(shown) = self.shown.clone() else {
            return;
        };
        let state = self.session.read(cx).state();
        let action = match shown.kind {
            Kind::Picture if next != Some(Kind::Picture) => Some(Action::CloseImage),
            Kind::Video => {
                self.watch = None;
                Some(Action::Video(VideoCommand::Stop))
            }
            Kind::Voice => state
                .voice_message
                .as_ref()
                .filter(|voice| voice.item == shown.item && voice.playing)
                .map(|_| Action::ToggleVoiceMessage(shown.item)),
            Kind::Picture | Kind::File => None,
        };
        if let Some(action) = action {
            self.dispatch(action, cx);
        }
    }

    pub(in crate::overlay::viewer) fn close(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.shown.is_none() || self.zoom.closing {
            return;
        }
        self.zoom.close();
        self.menu = false;
        self.hold.release(window);
        cx.notify();
    }

    pub(in crate::overlay::viewer) fn finish(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        self.leave(None, cx);
        self.shown = None;
        self.texture.clear(window);
        for mut thumb in self.thumbs.drain(..) {
            thumb.clear(window);
        }
        self.hold.release(window);
        cx.notify();
    }

    pub(super) fn sync(
        &mut self,
        session: Entity<Session>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let Some(shown) = &self.shown else {
            return;
        };
        let state = session.read(cx).state();
        let gone = state.message(&shown.item).is_none();
        if gone || (shown.kind == Kind::Picture && state.viewer.is_none()) {
            self.finish(window, cx);
        } else {
            cx.notify();
        }
    }
}
