use gpui::SharedString;

use crate::{MenuItem, TextMenuEntry};

fn item(id: SharedString, entry: &TextMenuEntry) -> MenuItem {
    match entry {
        TextMenuEntry::Check {
            label,
            checked,
            toggle,
        } => {
            let toggle = toggle.clone();
            MenuItem::new(id, label.clone())
                .checked(*checked)
                .on_click(move |_, _, cx| toggle(cx))
        }
        TextMenuEntry::Link { label, open } => {
            let open = open.clone();
            MenuItem::new(id, label.clone()).on_click(move |_, _, cx| open(cx))
        }
        TextMenuEntry::Submenu { label, entries } => {
            MenuItem::new(id.clone(), label.clone()).children(items(&id, entries))
        }
    }
}

pub(super) fn items(prefix: &str, entries: &[TextMenuEntry]) -> Vec<MenuItem> {
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| item(SharedString::from(format!("{prefix}-{index}")), entry))
        .collect()
}
