use gpui::{AnyElement, Pixels};
use selixyyap_gpui_kit::{Decor, ModalSize};

use super::Sheet;

impl Sheet {
    pub(crate) fn centered(mut self) -> Self {
        self.modal = self.modal.centered();
        self
    }

    pub(crate) fn action_bar(mut self) -> Self {
        self.modal = self.modal.action_bar();
        self
    }

    pub(crate) fn overlay(mut self, overlay: Option<AnyElement>) -> Self {
        self.overlays.extend(overlay);
        self
    }

    pub(crate) fn palette(mut self) -> Self {
        self.modal = self.modal.palette().size(ModalSize::Search);
        self
    }

    pub(crate) fn decorate(
        mut self,
        decorate: impl FnOnce(Pixels, Pixels) -> Decor + 'static,
    ) -> Self {
        self.modal = self.modal.decorate(decorate);
        self
    }
}
