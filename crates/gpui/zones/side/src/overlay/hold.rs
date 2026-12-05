use gpui::{App, FocusHandle, KeyDownEvent, Window};

const ESCAPE: &str = "escape";

pub struct Hold {
    focus: FocusHandle,
    before: Option<FocusHandle>,
}

impl Hold {
    pub fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle(),
            before: None,
        }
    }

    pub fn handle(&self) -> &FocusHandle {
        &self.focus
    }

    pub fn take(&mut self, window: &mut Window, cx: &App) {
        if !self.focus.is_focused(window) {
            self.before = window.focused(cx);
            window.focus(&self.focus);
        }
    }

    pub fn release(&mut self, window: &mut Window) {
        let before = self.before.take();
        if !self.focus.is_focused(window) {
            return;
        }
        match before {
            Some(before) => window.focus(&before),
            None => window.blur(),
        }
    }
}

pub fn escapes(event: &KeyDownEvent) -> bool {
    event.keystroke.key == ESCAPE
}
