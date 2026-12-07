use std::ops::Range;

use crate::host::Completion;

#[derive(Default)]
pub struct Bubble {
    pub(super) words: Vec<String>,
    pub(super) range: Range<usize>,
    pub(super) text: String,
    pub(super) index: usize,
    pub(super) dismissed: Option<(usize, String)>,
    pub(super) language: Option<String>,
}

impl Bubble {
    pub fn words(&self) -> &[String] {
        &self.words
    }

    pub fn start(&self) -> usize {
        self.range.start
    }

    pub fn lit(&self) -> usize {
        self.index.checked_rem(self.words.len()).unwrap_or(0)
    }

    pub fn step(&mut self, by: i32) {
        let count = self.words.len() as i64;
        if count > 0 {
            self.index = (self.lit() as i64 + i64::from(by)).rem_euclid(count) as usize;
        }
    }

    pub fn answered(&mut self, text: String, found: Option<Completion>) {
        let closed = |found: &Completion| {
            let typed = text.get(found.range.clone()).unwrap_or("");
            self.dismissed
                .as_ref()
                .is_some_and(|(at, word)| *at == found.range.start && word == typed)
        };
        let Some(found) = found.filter(|found| !closed(found)) else {
            self.words.clear();
            return;
        };
        self.dismissed = None;
        if self.words != found.words {
            self.index = 0;
        }
        self.range = found.range;
        self.words = found.words;
        self.text = text;
    }
}
