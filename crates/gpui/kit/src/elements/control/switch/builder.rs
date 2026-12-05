use gpui::{App, ElementId, IntoElement, Window};

use crate::Listener;

#[derive(IntoElement)]
pub struct Switch {
    pub(super) id: ElementId,
    pub(super) on: bool,
    pub(super) disabled: bool,
    pub(super) toggle: Option<Listener<bool>>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            disabled: false,
            toggle: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_toggle(mut self, listener: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.toggle = Some(std::rc::Rc::new(listener));
        self
    }
}
