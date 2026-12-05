use gpui::{AnyElement, IntoElement, StyleRefinement};

#[derive(Default, IntoElement)]
pub struct Page {
    pub(super) header: Option<AnyElement>,
    pub(super) start: Vec<AnyElement>,
    pub(super) content: Vec<AnyElement>,
    pub(super) end: Vec<AnyElement>,
    pub(super) style: StyleRefinement,
}

impl Page {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    pub fn start(mut self, panel: impl IntoElement) -> Self {
        self.start.push(panel.into_any_element());
        self
    }

    pub fn end(mut self, panel: impl IntoElement) -> Self {
        self.end.push(panel.into_any_element());
        self
    }
}
