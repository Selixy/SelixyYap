use gpui::Pixels;

use crate::elements::overlay::modal::{Decor, Modal};

impl Modal {
    pub fn palette(mut self) -> Self {
        self.palette = true;
        self
    }

    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }

    pub fn action_bar(mut self) -> Self {
        self.action_bar = true;
        self
    }

    pub fn decorate(mut self, decorate: impl FnOnce(Pixels, Pixels) -> Decor + 'static) -> Self {
        self.decorate = Some(Box::new(decorate));
        self
    }
}
