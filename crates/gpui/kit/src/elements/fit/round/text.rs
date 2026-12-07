use std::ops::Range;

use gpui::{HighlightStyle, IntoElement, ShapedLine, SharedString, TextStyle, Window};

use crate::elements::fit::Line;

pub struct RoundText {
    line: Line,
    strong: HighlightStyle,
}

impl RoundText {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            line: Line {
                text: text.into(),
                marks: Vec::new(),
            },
            strong: HighlightStyle::default(),
        }
    }

    pub fn strong(mut self, marks: Vec<Range<usize>>, strong: HighlightStyle) -> Self {
        self.line.marks = marks;
        self.strong = strong;
        self
    }

    pub(super) fn shaped(&self, style: &TextStyle, window: &Window) -> ShapedLine {
        self.line.shape(style, self.strong, window)
    }
}

impl IntoElement for RoundText {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}
