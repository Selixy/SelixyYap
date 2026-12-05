use gpui::{AnyElement, Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{Separator, metrics};

use super::{heading, note};
use crate::ui::{PAGE_GAP, Ui};

pub fn stack() -> Div {
    div().flex().flex_col().w_full().gap(px(metrics::SPACE_XS))
}

pub fn page() -> Div {
    stack().gap(px(PAGE_GAP))
}

pub fn line() -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .gap(px(metrics::SPACE_SM))
}

pub fn rule() -> Separator {
    Separator::horizontal()
}

pub fn group<S>(
    ui: Ui<'_, S>,
    words: impl Into<SharedString>,
    about: Option<SharedString>,
    part: impl IntoElement,
) -> AnyElement {
    stack()
        .child(heading(ui, words))
        .children(about.map(|about| note(ui, about)))
        .child(part)
        .into_any_element()
}
