use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use crate::common::{Ui, heading, note, stack};

pub(crate) fn empty(
    ui: Ui<'_>,
    title: impl Into<SharedString>,
    words: impl Into<SharedString>,
) -> AnyElement {
    div()
        .flex()
        .flex_1()
        .items_center()
        .justify_center()
        .child(
            stack()
                .items_center()
                .text_center()
                .gap(px(metrics::SPACE_XS))
                .child(heading(ui, title))
                .child(note(ui, words)),
        )
        .into_any_element()
}
