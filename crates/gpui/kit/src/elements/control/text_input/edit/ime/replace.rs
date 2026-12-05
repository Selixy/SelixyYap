use std::ops::Range;

use gpui::Context;

use crate::{TextInput, TextInputEvent};

impl TextInput {
    pub fn replace(&mut self, range: Range<usize>, text: &str, cx: &mut Context<'_, Self>) {
        let start = self.content.floor_char_boundary(range.start);
        let end = self.content.floor_char_boundary(range.end).max(start);
        let text = self.sanitized(text);
        if start == end && text.is_empty() {
            return;
        }
        self.content.replace_range(start..end, &text);
        let after = start + text.len();
        self.selected = after..after;
        self.reversed = false;
        self.marked = None;
        self.goal = None;
        self.hide_format_bar();
        cx.emit(TextInputEvent::Changed);
        cx.notify();
    }

    pub fn insert(&mut self, text: &str, cx: &mut Context<'_, Self>) {
        let range = self.marked.clone().unwrap_or_else(|| self.selected.clone());
        self.replace(range, text, cx);
    }

    pub fn selected_text(&self) -> Option<&str> {
        self.content
            .get(self.selected.clone())
            .filter(|text| !text.is_empty())
    }

    pub(crate) fn sanitized(&self, text: &str) -> String {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        if self.is_multiline() {
            text
        } else {
            text.replace('\n', " ")
        }
    }
}
