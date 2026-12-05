use gpui::{App, Context, FocusHandle, Focusable, SharedString};

use super::TextInput;

impl TextInput {
    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<'_, Self>) {
        self.content = self.sanitized(text);
        self.selected = self.content.len()..self.content.len();
        self.reversed = false;
        self.marked = None;
        self.goal = None;
        self.hide_format_bar();
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<'_, Self>) {
        self.set_text("", cx);
    }

    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<'_, Self>,
    ) {
        self.placeholder = placeholder.into();
        cx.notify();
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}
