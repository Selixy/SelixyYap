// L'onglet de la barre d'en-tête d'une page, avec une variante d'appel à l'action.

use gpui::{ClickEvent, ElementId, IntoElement, SharedString};

use crate::Listener;

#[derive(IntoElement)]
pub struct Tab {
    pub(super) id: ElementId,
    pub(super) label: SharedString,
    pub(super) selected: bool,
    pub(super) call: bool,
    pub(super) underline: bool,
    pub(super) click: Option<Listener<ClickEvent>>,
}

impl Tab {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            selected: false,
            call: false,
            underline: false,
            click: None,
        }
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn call(mut self) -> Self {
        self.call = true;
        self
    }

    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }
}
