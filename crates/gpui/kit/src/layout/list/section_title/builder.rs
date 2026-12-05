use gpui::{AnyElement, App, ClickEvent, ElementId, IntoElement, SharedString, Window};

use crate::{Listener, metrics};

#[derive(IntoElement)]
pub struct SectionTitle {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) collapsed: Option<bool>,
    pub(super) trailing: Option<AnyElement>,
    pub(super) click: Option<Listener<ClickEvent>>,
    pub(super) spacing: (f32, f32),
}

impl SectionTitle {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            collapsed: None,
            trailing: None,
            click: None,
            spacing: (metrics::SPACE_LG, metrics::SPACE_XXS),
        }
    }

    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = Some(collapsed);
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    pub fn spacing(mut self, above: f32, below: f32) -> Self {
        self.spacing = (above, below);
        self
    }

    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }
}
