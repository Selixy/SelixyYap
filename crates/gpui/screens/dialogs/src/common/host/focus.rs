use gpui::{App, FocusHandle, Window};

pub(super) struct Hold {
    focus: FocusHandle,
    before: Option<FocusHandle>,
}

impl Hold {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            focus: cx.focus_handle(),
            before: None,
        }
    }

    pub(super) fn handle(&self) -> &FocusHandle {
        &self.focus
    }

    pub(super) fn take(&mut self, field: Option<FocusHandle>, window: &mut Window, cx: &App) {
        if !self.focus.contains_focused(window, cx) {
            self.before = window.focused(cx);
        }
        window.focus(field.as_ref().unwrap_or(&self.focus));
    }

    pub(super) fn release(&mut self, window: &mut Window, cx: &App) {
        let before = self.before.take();
        if !self.focus.contains_focused(window, cx) {
            return;
        }
        match before {
            Some(before) => window.focus(&before),
            None => window.blur(),
        }
    }
}
