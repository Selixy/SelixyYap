use gpui::{Pixels, Point, SharedString, TextRun, Window, WrappedLine};

#[derive(Default)]
pub(crate) struct TextLayout {
    pub(super) lines: Vec<WrappedLine>,
    pub(super) line_height: Pixels,
    pub(super) mask: Option<Vec<usize>>,
}

#[derive(Default)]
pub(crate) struct ViewState {
    pub(crate) layout: TextLayout,
    pub(crate) origin: Point<Pixels>,
    pub(crate) scroll: Point<Pixels>,
}

impl TextLayout {
    pub(crate) fn shape(
        text: SharedString,
        run: &[TextRun],
        font_size: Pixels,
        wrap: Option<Pixels>,
        line_height: Pixels,
        window: &Window,
    ) -> Self {
        let lines = window
            .text_system()
            .shape_text(text, font_size, run, wrap, None)
            .map(|lines| lines.into_vec())
            .unwrap_or_default();
        Self {
            lines,
            line_height,
            mask: None,
        }
    }

    pub(crate) fn lines(&self) -> &[WrappedLine] {
        &self.lines
    }

    pub(crate) fn line_height(&self) -> Pixels {
        self.line_height
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub(crate) fn rows(&self) -> usize {
        self.lines
            .iter()
            .map(|line| line.wrap_boundaries().len() + 1)
            .sum()
    }
}
