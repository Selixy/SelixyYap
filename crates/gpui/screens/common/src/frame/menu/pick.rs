use std::rc::Rc;

use gpui::{App, ClickEvent, SharedString, Window};

#[derive(Clone)]
pub struct Pick {
    pub label: SharedString,
    pub chosen: bool,
    pub danger: bool,
    pub disabled: bool,
    pub(super) action: Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>,
}

impl Pick {
    pub fn new(
        label: impl Into<SharedString>,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            chosen: false,
            danger: false,
            disabled: false,
            action: Rc::new(action),
        }
    }

    pub fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }
}
