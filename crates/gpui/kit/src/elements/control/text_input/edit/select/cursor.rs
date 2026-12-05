use std::ops::Range;

use gpui::Context;

use crate::TextInput;

impl TextInput {
    pub fn cursor(&self) -> usize {
        if self.reversed {
            self.selected.start
        } else {
            self.selected.end
        }
    }

    pub fn selection(&self) -> Range<usize> {
        self.selected.clone()
    }

    pub fn move_to(&mut self, offset: usize, cx: &mut Context<'_, Self>) {
        let offset = self.content.floor_char_boundary(offset);
        self.selected = offset..offset;
        self.reversed = false;
        self.hide_format_bar();
        cx.notify();
    }

    pub fn select_to(&mut self, offset: usize, cx: &mut Context<'_, Self>) {
        let offset = self.content.floor_char_boundary(offset);
        let anchor = if self.reversed {
            self.selected.end
        } else {
            self.selected.start
        };
        self.reversed = offset < anchor;
        self.selected = offset.min(anchor)..offset.max(anchor);
        cx.notify();
    }

    pub fn select_all(&mut self, cx: &mut Context<'_, Self>) {
        self.selected = 0..self.content.len();
        self.reversed = false;
        cx.notify();
    }
}
