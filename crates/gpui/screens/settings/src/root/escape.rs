use gpui::Context;
use selixyyap_core::application::Action;

use super::Settings;

impl Settings {
    pub(crate) fn dispatch(&mut self, action: Action, cx: &mut Context<'_, Self>) {
        self.session
            .update(cx, |session, cx| session.dispatch(action, cx));
    }

    pub(crate) fn end_preview(&mut self, cx: &mut Context<'_, Self>) {
        if self.session.read(cx).app().previewing_client_theme() {
            self.dispatch(Action::ShowClientTheme(None), cx);
        }
    }

    pub(crate) fn escape(&mut self, cx: &mut Context<'_, Self>) {
        if self.logging_out {
            self.logging_out = false;
            cx.notify();
            return;
        }
        self.close(cx);
    }

    pub(crate) fn close(&mut self, cx: &mut Context<'_, Self>) {
        let has_editor = self.session.read(cx).state().profile_editor.is_some();
        if has_editor {
            self.dispatch(Action::CloseProfileEditor, cx);
        }
        self.end_preview(cx);
        self.search.update(cx, |search, cx| search.clear(cx));
        self.plugins.reset(cx);
        self.open = false;
        self.logging_out = false;
        cx.notify();
    }
}
