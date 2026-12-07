// The second menus of choices: how long to mute, which messages notify.
use gpui::{Entity, SharedString};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;

use crate::common::menu::{
    items::{Make, changing, notify},
    look::Choice,
};

pub(in crate::common::menu::items) fn submenu(
    id: &str,
    rows: Vec<Choice>,
    session: &Entity<Session>,
    place: &str,
    make: Make,
) -> Vec<MenuItem> {
    rows.into_iter()
        .enumerate()
        .map(|(index, row)| {
            let mut item = MenuItem::new(
                SharedString::from(format!("{id}-{index}")),
                SharedString::from(row.label),
            )
            .on_click(changing(session, place, row.change, make));
            if let Some(detail) = row.detail {
                item = item.sublabel(SharedString::from(detail));
            }
            if row.current {
                item = item.current(true);
            }
            item
        })
        .collect()
}

pub(in crate::common::menu::items) fn radios(
    id: &str,
    rows: Vec<Choice>,
    session: &Entity<Session>,
    place: &str,
) -> Vec<MenuItem> {
    let marks: Vec<bool> = rows.iter().map(|row| row.current).collect();
    submenu(id, rows, session, place, notify)
        .into_iter()
        .zip(marks)
        .map(|(item, on)| item.current(false).radio(on))
        .collect()
}
