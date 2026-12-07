use gpui::{AnyElement, ElementId, IntoElement, ScrollHandle, StyleRefinement};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scrollbar {
    #[default]
    Thin,
    ThinFade,
    Auto,
    AutoThemed,
    AutoFade,
    None,
}

#[derive(IntoElement)]
pub struct Scroller {
    pub(super) id: ElementId,
    pub(super) bar: Scrollbar,
    pub(super) handle: Option<ScrollHandle>,
    pub(super) content: Vec<AnyElement>,
    pub(super) style: StyleRefinement,
}

impl Scroller {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            bar: Scrollbar::default(),
            handle: None,
            content: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn bar(mut self, bar: Scrollbar) -> Self {
        self.bar = bar;
        self
    }

    pub fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}
