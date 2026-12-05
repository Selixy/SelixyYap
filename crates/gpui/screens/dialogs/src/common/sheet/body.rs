use gpui::{AnyElement, ParentElement, Styled, px};
use selixyyap_gpui_kit::{Modal, metrics};

use super::Sheet;
use crate::common::stack;

impl ParentElement for Sheet {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.parts.extend(elements);
    }
}

impl Sheet {
    pub(crate) fn into_modal(self) -> (Modal, Vec<AnyElement>) {
        let body = stack()
            .gap(px(metrics::DIALOG_SECTION_GAP))
            .children(self.parts);
        (self.modal.child(body), self.overlays)
    }
}
