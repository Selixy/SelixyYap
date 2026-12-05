use gpui::{ClipboardItem, Context, Window};

use crate::{CopyText, CutText, PasteText, TextInput};

impl TextInput {
    pub(crate) fn copy(&mut self, _: &CopyText, _window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Some(text) = self.selected_text().filter(|_| !self.masked) {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
        }
    }

    pub(crate) fn cut(&mut self, _: &CutText, _window: &mut Window, cx: &mut Context<'_, Self>) {
        if let Some(text) = self.selected_text().filter(|_| !self.masked) {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
            self.insert("", cx);
        }
    }

    pub(crate) fn paste(
        &mut self,
        _: &PasteText,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        match cx.read_from_clipboard().and_then(|item| item.text()) {
            Some(text) => self.insert(&text, cx),
            None => cx.propagate(),
        }
    }
}
