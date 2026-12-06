use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::{Glyph, Icon, metrics};

use crate::common::{Ui, boxed, checkbox, described, label, line, setting_row, stack};

pub(crate) fn options(ui: Ui<'_>, shown: Vec<(SharedString, bool)>) -> AnyElement {
    stack()
        .gap(px(metrics::SPACE_SM))
        .children(shown.into_iter().map(|(title, chosen)| {
            line()
                .gap(px(metrics::SPACE_XS))
                .child(checkbox(ui, chosen, true))
                .child(label(ui, title))
                .into_any_element()
        }))
        .into_any_element()
}

pub(crate) fn picker(ui: Ui<'_>, shown: SharedString, width: f32) -> AnyElement {
    div()
        .w(px(width))
        .child(
            boxed(ui, shown).child(
                Glyph::new(Icon::ChevronDown)
                    .size(metrics::ICON_SMALL)
                    .color(ui.ink(|theme| theme.secondary)),
            ),
        )
        .into_any_element()
}

pub(crate) fn select_row(
    ui: Ui<'_>,
    label: impl Into<SharedString>,
    about: SharedString,
    shown: SharedString,
    width: f32,
) -> AnyElement {
    setting_row(
        ui,
        label,
        described(ui, about),
        Some(picker(ui, shown, width)),
    )
}
