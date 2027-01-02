use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_core::{i18n::tr, network};
use selixyyap_gpui_kit::{ButtonKind, Switch, metrics};
use selixyyap_plugins::{Kept, Plugin, Status, program_of, status};

use super::messenger::account;
use crate::common::{Ui, button, note, problem, setting_row};

fn status_words(status: Status) -> &'static str {
    match status {
        Status::NotAdded => tr("settings.plugins.not_added"),
        Status::Missing => tr("settings.plugins.file_missing"),
        Status::Added => tr("common.off"),
        Status::Active => tr("settings.plugins.on"),
    }
}

fn control(ui: Ui<'_>, plugin: &Plugin, status: Status) -> AnyElement {
    let id = SharedString::from(plugin.id.clone());
    let plugin = plugin.clone();
    match status {
        Status::Active | Status::Added => {
            let on = status == Status::Active;
            let switch = ui
                .handle
                .act(move |screen, _, cx| screen.switch_plugin(&plugin, !on, cx));
            div()
                .flex()
                .items_center()
                .gap(px(metrics::SPACE_XS))
                .child(note(ui, tr("settings.plugins.enable")))
                .child(
                    Switch::new(id, on)
                        .on_toggle(move |_, window, cx| switch(&Default::default(), window, cx)),
                )
                .into_any_element()
        }
        Status::NotAdded | Status::Missing => {
            let add = ui
                .handle
                .act(move |screen, _, cx| screen.add_plugin(&plugin, cx));
            button(id, tr("common.add"), ButtonKind::Secondary, Some(add)).into_any_element()
        }
    }
}

fn install_hint(plugin: &Plugin) -> String {
    format!(
        "{} {}",
        tr("settings.plugins.file_missing"),
        program_of(plugin).display(),
    )
}

pub(in super::super) fn plugin_row(ui: Ui<'_>, plugin: &Plugin, kept: Option<&Kept>) -> AnyElement {
    let status = status(kept);
    let mut under = vec![note(ui, plugin.id.clone()).into_any_element()];
    if !plugin.description.is_empty() {
        under.push(note(ui, plugin.description.clone()).into_any_element());
    }
    if let Some(binary) = kept.and_then(|kept| kept.binary.as_ref()) {
        under.push(note(ui, binary.display().to_string()).into_any_element());
    }
    if ui.screen.plugins.missing.as_ref() == Some(&plugin.id) {
        under.push(problem(ui, install_hint(plugin)).into_any_element());
    }
    let trailing = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(metrics::SPACE_SM))
        .child(note(ui, status_words(status)))
        .child(control(ui, plugin, status));
    let row = setting_row(
        ui,
        plugin.name.clone(),
        under,
        Some(trailing.into_any_element()),
    );
    let messenger = network::of_plugin(&plugin.id).filter(|_| status == Status::Active);
    match messenger {
        Some(network) => div()
            .flex()
            .flex_col()
            .child(row)
            .child(account(ui, network))
            .into_any_element(),
        None => row,
    }
}
