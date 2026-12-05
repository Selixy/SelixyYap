use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{Separator, metrics};

use super::{intro, title};
use crate::common::Ui;

pub(crate) struct Page {
    head: Vec<AnyElement>,
    sections: Vec<AnyElement>,
}

pub(crate) fn layer() -> Page {
    Page {
        head: Vec::new(),
        sections: Vec::new(),
    }
}

impl Page {
    pub fn head(mut self, ui: Ui<'_>, words: impl Into<SharedString>) -> Self {
        self.head.push(title(ui, words).into_any_element());
        self
    }

    pub fn about(mut self, ui: Ui<'_>, words: impl Into<SharedString>) -> Self {
        self.head.push(intro(ui, words).into_any_element());
        self
    }

    pub fn child(mut self, section: impl IntoElement) -> Self {
        self.sections.push(section.into_any_element());
        self
    }
}

impl IntoElement for Page {
    type Element = gpui::Div;

    fn into_element(self) -> Self::Element {
        let gap = px(metrics::PAGE_SECTION_GAP);
        let mut column = div().flex().flex_col().w_full().gap(gap);
        column = column.child(
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XS))
                .children(self.head),
        );
        for (index, section) in self.sections.into_iter().enumerate() {
            if index > 0 {
                column = column.child(Separator::horizontal());
            }
            column = column.child(section);
        }
        column
    }
}
