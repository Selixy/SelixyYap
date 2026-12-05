use std::ops::Range;

use gpui::{Pixels, Point};
use selixyyap_chat_core::Flow;

use crate::flow::paint::Placed;

impl Flow for Placed {
    fn length(&self) -> usize {
        self.text.len()
    }

    fn nearest(&self, point: Point<Pixels>) -> usize {
        self.boundary(point)
    }

    fn word(&self, index: usize) -> Range<usize> {
        self.word_range(index)
    }

    fn line(&self, index: usize) -> Range<usize> {
        self.line_range(index)
    }

    fn text(&self, range: Range<usize>) -> String {
        let mut out = String::new();
        let mut at = range.start;
        for inset in &self.insets {
            if inset.range.end <= range.start || inset.range.start >= range.end {
                continue;
            }
            if inset.range.start > at {
                out.push_str(&self.text[at..inset.range.start]);
            }
            out.push_str(inset.copy());
            at = inset.range.end;
        }
        if at < range.end {
            out.push_str(&self.text[at..range.end]);
        }
        out
    }
}
