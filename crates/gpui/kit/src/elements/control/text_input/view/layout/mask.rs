use gpui::Context;

use super::TextLayout;
use crate::TextInput;

pub(crate) const MASK: char = '•';

impl TextInput {
    pub fn masked(mut self) -> Self {
        self.masked = true;
        self
    }

    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<'_, Self>) {
        self.masked = masked;
        cx.notify();
    }
}

impl TextLayout {
    pub(crate) fn masking(mut self, input: &TextInput) -> Self {
        self.mask = input.masked.then(|| {
            let content = &input.content;
            let starts = content.char_indices().map(|(at, _)| at);
            starts.chain([content.len()]).collect()
        });
        self
    }

    pub(super) fn shown_index(&self, index: usize, inward: bool) -> usize {
        match &self.mask {
            None => index,
            Some(starts) if inward => {
                let char_at = (index / MASK.len_utf8()).min(starts.len() - 1);
                starts[char_at]
            }
            Some(starts) => MASK.len_utf8() * starts.partition_point(|&start| start < index),
        }
    }
}
