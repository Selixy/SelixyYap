use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, ParentElement, SharedString, Styled,
    Window, div, px,
};
use selixyyap_core::{
    i18n::tr,
    keybinds::{Action, Binding, Shortcut},
};
use selixyyap_gpui_kit::{ButtonKind, Icon, IconButton, metrics};
use selixyyap_settings::BindingChange;

use super::{capture::toggle, change::change};
use crate::common::{Pick, Toggle, Ui, boxed, button, heading, line, note, select, stack};

const KEYS_WIDTH: f32 = 180.0;

pub(super) fn keybind_row(
    ui: Ui<'_>,
    row: usize,
    binding: &Binding,
    recording: Option<&str>,
) -> AnyElement {
    let picks = Action::OFFERED
        .iter()
        .enumerate()
        .map(|(index, action)| {
            let apply = change(ui, BindingChange::Action(row, index));
            Pick::new(tr(action.label()), apply).chosen(*action == binding.action)
        })
        .collect();
    let actions = stack()
        .child(heading(ui, tr("settings.keybinds.keybind_action")))
        .child(select(
            ui,
            ElementId::Name(SharedString::from(format!("keybind-action-{row}"))),
            tr(binding.action.label()),
            picks,
        ));

    let keys = binding
        .keys
        .as_ref()
        .map(Shortcut::name)
        .unwrap_or_default();
    let label = if recording.is_some() {
        tr("settings.keybinds.stop_recording")
    } else if keys.is_empty() {
        tr("settings.keybinds.record_keybind")
    } else {
        tr("settings.keybinds.edit_keybind")
    };
    let screen = ui.handle.screen();
    let record = button(
        ElementId::Name(SharedString::from(format!("record-keybind-{row}"))),
        label,
        if recording.is_some() {
            ButtonKind::Danger
        } else {
            ButtonKind::Secondary
        },
        Some(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
            toggle(row, &screen, window, cx);
        }),
    );
    let shown = recording.map_or(keys, str::to_owned);
    let captured = stack()
        .child(heading(ui, tr("settings.keybinds.keybind")))
        .child(
            line()
                .child(div().w(px(KEYS_WIDTH)).child(boxed(ui, shown)))
                .child(record),
        );

    let enabled = binding.enabled;
    let toggle_enabled = Toggle::new("", enabled).row(
        ui,
        ElementId::Name(SharedString::from(format!("keybind-toggle-{row}"))),
        Some(change(ui, BindingChange::Enable(row, !enabled))),
    );
    let remove = IconButton::new(
        ElementId::Name(SharedString::from(format!("delete-keybind-{row}"))),
        Icon::Trash2,
    )
    .tooltip(tr("settings.keybinds.remove_keybind"))
    .on_click(change(ui, BindingChange::Remove(row)));

    stack()
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
        .child(
            line()
                .items_start()
                .gap(px(metrics::SPACE_SM))
                .child(div().flex_1().child(actions))
                .child(div().flex_1().child(captured))
                .child(toggle_enabled)
                .child(remove),
        )
        .child(note(ui, tr(binding.action.description())))
        .into_any_element()
}
