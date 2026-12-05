use gpui::{App, KeyDownEvent, Window};

use crate::select::handle::Selection;

impl Selection {
    pub fn key_down(&self, event: &KeyDownEvent, _window: &mut Window, cx: &mut App) -> bool {
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "escape" if !self.is_empty() => self.clear(cx),
            "c" if keystroke.modifiers.secondary() && !self.is_empty() => self.copy(cx),
            _ => return false,
        }
        true
    }
}
