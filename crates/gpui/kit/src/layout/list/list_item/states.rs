use gpui::{App, ClickEvent, MouseDownEvent, Window};

use super::ListItem;

impl ListItem {
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn on_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.click = Some(std::rc::Rc::new(listener));
        self
    }

    pub fn on_context_menu(
        mut self,
        listener: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.context_menu = Some(std::rc::Rc::new(listener));
        self
    }

    pub fn on_dwell(mut self, listener: impl Fn(&mut App) + 'static) -> Self {
        self.dwell = Some(std::rc::Rc::new(listener));
        self
    }
}
