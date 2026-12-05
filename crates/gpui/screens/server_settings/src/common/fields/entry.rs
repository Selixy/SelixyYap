use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};
use selixyyap_gpui_kit::metrics;

use crate::common::{Ui, boxed};

pub(crate) fn entry(
    ui: Ui<'_>,
    (key, item): (&'static str, &str),
    shown: &str,
    editable: bool,
) -> AnyElement {
    match ui.screen.fields.input(key, item).filter(|_| editable) {
        Some(input) => div().w_full().child(input).into_any_element(),
        None => boxed(ui, shown.to_owned())
            .opacity(metrics::DISABLED_OPACITY)
            .into_any_element(),
    }
}
