use gpui::{AnyElement, ElementId, IntoElement, SharedString};
use selixyyap_gpui_kit::{Modal, ModalSize};

pub(crate) struct Sheet {
    pub(super) modal: Modal,
    pub(super) parts: Vec<AnyElement>,
    pub(super) overlays: Vec<AnyElement>,
}

impl Sheet {
    pub(crate) fn new(id: impl Into<ElementId>) -> Self {
        Self {
            modal: Modal::new(id).size(ModalSize::Form),
            parts: Vec::new(),
            overlays: Vec::new(),
        }
    }

    pub(crate) fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.modal = self.modal.title(title);
        self
    }

    pub(crate) fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.modal = self.modal.subtitle(subtitle);
        self
    }

    pub(crate) fn size(mut self, size: ModalSize) -> Self {
        self.modal = self.modal.size(size);
        self
    }

    pub(crate) fn footer(mut self, action: impl IntoElement) -> Self {
        self.modal = self.modal.footer(action);
        self
    }
}
