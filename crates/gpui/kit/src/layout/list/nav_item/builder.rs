use gpui::{App, ClickEvent, ElementId, IntoElement, SharedString, Window};

use crate::{Icon, Listener};

#[derive(IntoElement)]
pub struct NavItem {
    pub(super) id: ElementId,
    pub(super) icon: Option<Icon>,
    pub(super) label: SharedString,
    pub(super) selected: bool,
    pub(super) danger: bool,
    pub(super) external: bool,
    pub(super) click: Option<Listener<ClickEvent>>,
}

impl NavItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: label.into(),
            selected: false,
            danger: false,
            external: false,
            click: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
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
