use gpui::{App, ClickEvent, ElementId, IntoElement, SharedString, Window};

use crate::Listener;

#[derive(IntoElement)]
pub struct NavSub {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) selected: bool,
    pub(super) click: Option<Listener<ClickEvent>>,
}

impl NavSub {
    pub(super) fn is_selected(&self) -> bool {
        self.selected
    }

    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: false,
            click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(click));
        self
    }
}
