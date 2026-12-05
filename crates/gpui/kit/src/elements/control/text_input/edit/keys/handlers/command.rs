use gpui::{Context, Window};

use crate::{CancelText, InsertNewline, SubmitText, TextInput, TextInputEvent};

impl TextInput {
    pub(crate) fn submit(
        &mut self,
        _: &SubmitText,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        cx.emit(TextInputEvent::Submitted);
    }

    pub(crate) fn newline(
        &mut self,
        _: &InsertNewline,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.is_multiline() {
            self.insert("\n", cx);
        } else {
            cx.propagate();
        }
    }

    pub(crate) fn cancel(
        &mut self,
        _: &CancelText,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        if self.close_menu(cx) {
            return;
        }
        cx.emit(TextInputEvent::Cancelled);
        cx.propagate();
    }
}
