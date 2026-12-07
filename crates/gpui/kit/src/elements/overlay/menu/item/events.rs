use gpui::{App, ClickEvent, Window};

use super::MenuItem;

impl MenuItem {
    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }

    pub fn on_hover(mut self, listener: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.hover = Some(std::rc::Rc::new(listener));
        self
    }

    pub(crate) fn keeps_menu(&self) -> bool {
        self.checked.is_some() || self.radio.is_some() || (self.submenu && self.click.is_none())
    }
}
