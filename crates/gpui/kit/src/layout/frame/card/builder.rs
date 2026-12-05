use gpui::{AnyElement, ElementId, IntoElement, StyleRefinement};

#[derive(IntoElement)]
pub struct Card {
    pub(super) id: ElementId,
    pub(super) head: Option<AnyElement>,
    pub(super) sections: Vec<AnyElement>,
    pub(super) style: StyleRefinement,
}

impl Card {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            head: None,
            sections: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn head(mut self, head: impl IntoElement) -> Self {
        self.head = Some(head.into_any_element());
        self
    }

    pub fn section(mut self, section: impl IntoElement) -> Self {
        self.sections.push(section.into_any_element());
        self
    }
}
