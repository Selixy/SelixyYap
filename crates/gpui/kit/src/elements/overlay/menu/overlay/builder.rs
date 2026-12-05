use gpui::{ElementId, IntoElement};

use crate::MenuItem;

#[derive(IntoElement)]
pub struct MenuOverlay {
    pub(super) id: ElementId,
    pub(super) items: Vec<MenuItem>,
}

impl MenuOverlay {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
        }
    }

    pub fn item(mut self, mut item: MenuItem) -> Self {
        item.overlay = true;
        self.items.push(item);
        self
    }
}
