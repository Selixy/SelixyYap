use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::ButtonKind;

use super::super::Inert;
use crate::common::{Ui, button, line, link, note, open_support, stack};

pub(super) fn test_row(ui: Ui<'_>) -> AnyElement {
    let help = div()
        .flex()
        .flex_wrap()
        .items_center()
        .child(note(ui, tr("settings.devices.need_help")))
        .child(link(
            ui,
            "voice-troubleshooting",
            tr("settings.devices.troubleshooting_guide"),
            open_support,
        ))
        .child(note(ui, "."));
    stack()
        .child(line().child(button(
            "mic-test",
            tr("settings.devices.mic_test"),
            ButtonKind::Primary,
            None::<Inert>,
        )))
        .child(help)
        .into_any_element()
}
