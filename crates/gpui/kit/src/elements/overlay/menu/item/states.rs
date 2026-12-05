use gpui::{App, ClickEvent, IntoElement, Window};

use super::MenuItem;

impl MenuItem {
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    pub fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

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
        self.checked.is_some() || self.radio.is_some() || self.submenu
    }
}
