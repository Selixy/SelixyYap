use std::ops::Range;

use gpui::{HighlightStyle, Pixels, ShapedLine, SharedString, TextRun, TextStyle, Window};

#[derive(Clone)]
pub(super) struct Line {
    pub(super) text: SharedString,
    pub(super) marks: Vec<Range<usize>>,
}

impl Line {
    pub(super) fn runs(&self, base: &TextStyle, strong: HighlightStyle) -> Vec<TextRun> {
        let bold = base.clone().highlight(strong);
        let mut runs = Vec::new();
        let mut from = 0;
        for mark in &self.marks {
            if mark.start > from {
                runs.push(base.to_run(mark.start - from));
            }
            runs.push(bold.to_run(mark.len()));
            from = mark.end;
        }
        if from < self.text.len() {
            runs.push(base.to_run(self.text.len() - from));
        }
        runs
    }

    pub(super) fn shape(
        &self,
        base: &TextStyle,
        strong: HighlightStyle,
        window: &Window,
    ) -> ShapedLine {
        let font = base.font_size.to_pixels(window.rem_size());
        window
            .text_system()
            .shape_line(self.text.clone(), font, &self.runs(base, strong), None)
    }

    pub(super) fn width(
        &self,
        base: &TextStyle,
        strong: HighlightStyle,
        window: &Window,
    ) -> Pixels {
        self.shape(base, strong, window).width
    }
}
