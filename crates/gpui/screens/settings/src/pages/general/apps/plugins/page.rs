use gpui::{AnyElement, IntoElement};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::ButtonKind;
use selixyyap_plugins::{Plugin, Status, status};

use super::rows::plugin_row;
use crate::{
    common::{
        Dropdown, MenuHost, Pick, Ui, button, divided, group, note, page_section_with, problem,
    },
    frame::search_field,
};

fn add_button(ui: Ui<'_>) -> AnyElement {
    let import = ui.handle.act(|screen, _, cx| screen.pick_plugin(cx));
    let picks = vec![Pick::new(tr("settings.plugins.import_a_zip"), import)];
    let open = ui.handle.act(move |screen, event, _| {
        screen.open_menu(Dropdown::new(event.position(), picks.clone()));
    });
    button(
        "plugins-add",
        tr("common.add"),
        ButtonKind::Primary,
        Some(open),
    )
    .into_any_element()
}

fn matches(plugin: &Plugin, query: &str) -> bool {
    query.is_empty()
        || plugin.name.to_lowercase().contains(query)
        || plugin.id.contains(query)
        || plugin.description.to_lowercase().contains(query)
}

fn lists(ui: Ui<'_>) -> Vec<AnyElement> {
    let panel = &ui.screen.plugins;
    let query = panel.query.read(ui.cx).text().trim().to_lowercase();
    let kept = &ui.handle.session().read(ui.cx).layout().prefs.plugins;
    let (mut installed, mut available) = (Vec::new(), Vec::new());
    for plugin in panel.listed.iter().filter(|plugin| matches(plugin, &query)) {
        let found = kept.get(&*plugin.id);
        match status(found) {
            Status::NotAdded => available.push(plugin_row(ui, plugin, found)),
            _ => installed.push(plugin_row(ui, plugin, found)),
        }
    }
    let lists: Vec<AnyElement> = [
        (tr("settings.plugins.installed"), installed),
        (tr("settings.plugins.available"), available),
    ]
    .into_iter()
    .filter(|(_, rows)| !rows.is_empty())
    .map(|(title, rows)| group(ui, title, None, divided(rows)))
    .collect();
    if lists.is_empty() && !query.is_empty() {
        return vec![note(ui, tr("settings.plugins.no_plugin_matches")).into_any_element()];
    }
    lists
}

pub(crate) fn plugins_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    let panel = &ui.screen.plugins;
    let mut rows = vec![search_field(&panel.query, ui.cx).into_any_element()];
    if let Some((fine, words)) = &panel.note {
        let words = words.clone();
        let line = if *fine {
            note(ui, words)
        } else {
            problem(ui, words)
        };
        rows.push(line.into_any_element());
    }
    rows.extend(lists(ui));
    vec![page_section_with(
        ui,
        tr("common.plugins"),
        Some(add_button(ui)),
        rows,
    )]
}
