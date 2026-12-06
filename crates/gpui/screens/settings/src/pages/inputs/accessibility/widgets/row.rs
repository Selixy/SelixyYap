use gpui::{AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use selixyyap_gpui_kit::{Switch, metrics};

use crate::common::{Ui, described, note, setting_label, setting_row};

pub(crate) fn field_row(
    ui: Ui<'_>,
    label: impl Into<SharedString>,
    about: impl Into<SharedString>,
    body: AnyElement,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(metrics::SPACE_XXS))
        .child(setting_label(ui, label))
        .child(note(ui, about))
        .child(div().pt(px(metrics::SPACE_XS)).child(body))
        .into_any_element()
}

pub(crate) fn switch_row(
    ui: Ui<'_>,
    id: &'static str,
    label: impl Into<SharedString>,
    about: Option<SharedString>,
    on: bool,
) -> AnyElement {
    let under = about.map(|about| described(ui, about)).unwrap_or_default();
    let switch = Switch::new(ElementId::Name(id.into()), on);
    setting_row(ui, label, under, Some(switch.into_any_element()))
}

pub(crate) fn nothing(_: &ClickEvent, _: &mut Window, _: &mut App) {}
