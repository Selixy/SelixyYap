// The second menu of « Déplacer vers… »: the rail's folders, then the first and last places.
use gpui::{Entity, SharedString};
use selixyyap_core::{
    application::{Action, Application, ServerDrop, ServerMoves},
    i18n::tr,
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;
use selixyyap_nav::{RailGroup, folder_name, rail_groups};

use crate::common::menu::items::click::send;

fn moving(
    session: &Entity<Session>,
    place: &str,
    id: String,
    label: impl Into<SharedString>,
    drop: Option<ServerDrop>,
) -> MenuItem {
    let item = MenuItem::new(SharedString::from(id), label);
    let Some(drop) = drop else {
        return item.disabled(true);
    };
    let server = place.to_owned();
    item.on_click(send(session, move || Action::MoveServer {
        server: server.clone(),
        drop: drop.clone(),
    }))
}

fn folder_label(app: &Application, folder: &str) -> Option<String> {
    rail_groups(&app.state)
        .into_iter()
        .find_map(|group| match group {
            RailGroup::Folder(found, inside) if found.id == folder => {
                Some(folder_name(found, &inside))
            }
            _ => None,
        })
}

fn folders(
    id: &str,
    session: &Entity<Session>,
    app: &Application,
    place: &str,
    moves: &ServerMoves,
) -> MenuItem {
    let none = tr("place_menus.no_folder");
    let out = moves.out.clone();
    let mut rows = vec![moving(session, place, format!("{id}-out"), none, out)];
    for (index, (folder, drop)) in moves.folders.iter().enumerate() {
        let name = folder_label(app, folder).unwrap_or_default();
        let row = moving(session, place, format!("{id}-{folder}"), name, drop.clone());
        rows.push(if index == 0 { row.ruled() } else { row });
    }
    let id = SharedString::from(format!("{id}-folder"));
    MenuItem::new(id, tr("place_menus.folder")).children(rows)
}

fn ends(id: &str, session: &Entity<Session>, place: &str, moves: &ServerMoves) -> Vec<MenuItem> {
    let Some((first, last)) = moves.ends.clone() else {
        return Vec::new();
    };
    let (top, bottom) = if moves.inside {
        ("place_menus.first_in_folder", "place_menus.last_in_folder")
    } else {
        ("place_menus.first_in_list", "place_menus.last_in_list")
    };
    let first = moving(session, place, format!("{id}-first"), tr(top), first);
    let last = moving(session, place, format!("{id}-last"), tr(bottom), last);
    let first = if moves.folders.is_empty() {
        first
    } else {
        first.ruled()
    };
    vec![first, last]
}

pub(in crate::common::menu::items) fn destinations(
    id: &str,
    session: &Entity<Session>,
    app: &Application,
    place: &str,
) -> Vec<MenuItem> {
    let Some(moves) = app.server_moves(place) else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    if !moves.folders.is_empty() {
        rows.push(folders(id, session, app, place, &moves));
    }
    rows.extend(ends(id, session, place, &moves));
    rows
}
