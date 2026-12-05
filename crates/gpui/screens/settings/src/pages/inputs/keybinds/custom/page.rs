use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_settings::BindingChange;

use super::{
    capture::{current, listen},
    change::change,
    row::keybind_row,
};
use crate::common::{Ui, button, note, page_section_about};

pub(crate) fn custom_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let session = ui.handle.session();
    let keybinds = &session.read(ui.cx).layout().keybinds;
    let capture = current(ui.cx);
    let recording = capture.as_ref().and_then(|(_, shown)| shown.as_ref());

    let add = button(
        "add-keybind-btn",
        tr("settings.keybinds.add_a_keybind"),
        ButtonKind::Primary,
        Some(change(ui, BindingChange::Add)),
    );
    let empty = keybinds.is_empty().then(|| {
        note(
            ui,
            tr("settings.keybinds.you_haven_t_added_any_custom_keybinds_ye"),
        )
    });
    let rows = keybinds.iter().enumerate().map(|(row, binding)| {
        let shown = recording
            .filter(|(target, _)| *target == row)
            .map(|(_, shown)| shown.as_str());
        keybind_row(ui, row, binding, shown)
    });

    let mut content = vec![div().flex().child(add).into_any_element()];
    content.extend(empty.map(IntoElement::into_any_element));
    content.extend(rows);
    let section = page_section_about(
        ui,
        tr("settings.keybinds.custom_keybinds"),
        tr("settings.keybinds.keybinds_are_custom_keyboard_shortcuts_t"),
        content,
    );
    match capture {
        Some((focus, _)) => {
            let frame = div().id("keybinds-capture");
            let screen = ui.handle.screen();
            vec![
                listen(frame, &focus, session, &screen)
                    .child(section)
                    .into_any_element(),
            ]
        }
        None => vec![section],
    }
}
