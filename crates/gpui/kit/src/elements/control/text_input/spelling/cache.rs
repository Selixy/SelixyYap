// Remembers a field's misspelled words and looks again only when its text or the settings change.
use std::{cell::RefCell, ops::Range};

use gpui::{Hsla, TextRun, UnderlineStyle, px};

use crate::{TextInput, metrics};

#[derive(Default)]
pub(crate) struct Spelling {
    text: String,
    epoch: Option<u64>,
    found: Vec<Range<usize>>,
}

impl Spelling {
    fn refresh(&mut self, text: &str) {
        let epoch = selixyyap_spell::epoch();
        if self.epoch == Some(epoch) && self.text == text {
            return;
        }
        self.epoch = Some(epoch);
        self.text.clear();
        self.text.push_str(text);
        selixyyap_spell::misspellings(text, &mut self.found);
    }
}

impl TextInput {
    pub fn spelled(mut self) -> Self {
        self.spelling = Some(RefCell::default());
        self
    }

    pub(crate) fn spell_runs(&self, plain: &TextRun, wave: Hsla) -> Option<Vec<TextRun>> {
        let spelling = self.spelling.as_ref().filter(|_| self.marked.is_none())?;
        let mut spelling = spelling.borrow_mut();
        spelling.refresh(&self.content);
        let caret = self.cursor();
        let typing = self.selected.is_empty();
        let underline = Some(UnderlineStyle {
            color: Some(wave),
            thickness: px(metrics::BORDER),
            wavy: true,
        });
        let mut runs = Vec::new();
        let mut done = 0;
        for word in &spelling.found {
            if typing && word.start < caret && caret <= word.end {
                continue;
            }
            let part = |range: Range<usize>, underline| TextRun {
                len: range.len(),
                underline,
                ..plain.clone()
            };
            runs.push(part(done..word.start, None));
            runs.push(part(word.clone(), underline));
            done = word.end;
        }
        if runs.is_empty() {
            return None;
        }
        runs.push(TextRun {
            len: plain.len - done,
            ..plain.clone()
        });
        runs.retain(|run| run.len > 0);
        Some(runs)
    }
}
