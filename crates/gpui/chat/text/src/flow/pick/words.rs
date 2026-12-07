use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::flow::paint::Placed;

impl Placed {
    fn clip(&self, mut word: Range<usize>, index: usize) -> Range<usize> {
        for inset in &self.insets {
            let range = &inset.range;
            if range.start <= index && index < range.end {
                return range.clone();
            }
            if range.end <= index {
                word.start = word.start.max(range.end);
            } else if range.start >= index {
                word.end = word.end.min(range.start);
            }
        }
        word
    }

    pub(crate) fn word_range(&self, index: usize) -> Range<usize> {
        let index = index.min(self.text.len().saturating_sub(1));
        let word = self
            .text
            .split_word_bound_indices()
            .find(|(start, word)| *start <= index && index < start + word.len())
            .map_or(index..index, |(start, word)| start..start + word.len());
        self.clip(word, index)
    }

    pub(crate) fn line_range(&self, index: usize) -> Range<usize> {
        let index = index.min(self.text.len());
        let start = self.text[..index].rfind('\n').map_or(0, |at| at + 1);
        let end = self.text[index..]
            .find('\n')
            .map_or(self.text.len(), |at| index + at + 1);
        start..end
    }
}

#[cfg(test)]
mod tests {
    use gpui::{SharedString, TextLayout};
    use selixyyap_chat_core::Flow;

    use crate::flow::{Content, Inset, paint::Placed};

    fn placed(text: &str, insets: Vec<Inset>) -> Placed {
        Placed {
            text: SharedString::from(text.to_owned()),
            layout: TextLayout::default(),
            spans: Vec::new(),
            insets,
            bind: None,
            found: Vec::new(),
        }
    }

    #[test]
    fn a_double_click_takes_the_word_under_the_pointer() {
        let flow = placed("les terres, du prisme", Vec::new());
        assert_eq!(flow.word(6), 4..10);
        assert_eq!(flow.word(10), 10..11);
        assert_eq!(flow.word(21), 15..21);
    }

    #[test]
    fn a_triple_click_takes_the_line_with_its_break() {
        let flow = placed("one\ntwo\nthree", Vec::new());
        assert_eq!(flow.line(5), 4..8);
        assert_eq!(flow.line(9), 8..13);
    }

    #[test]
    fn an_emoji_copies_as_its_alt_and_is_one_word() {
        let inset = Inset {
            range: 2..7,
            content: Content::Picture {
                image: None,
                side: 16.0,
                alt: ":sob:".to_owned(),
            },
        };
        let flow = placed("a \u{2003}..b", vec![inset]);
        assert_eq!(flow.text(0..flow.length()), "a :sob:b");
        assert_eq!(flow.word(3), 2..7);
        assert_eq!(flow.text(4..flow.length()), ":sob:b");
    }
}
