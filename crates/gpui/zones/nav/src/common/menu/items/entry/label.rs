// The words, icon and look of one menu entry.
use gpui::SharedString;
use selixyyap_core::{
    application::{Application, MenuChoice},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_notify::mute_label;

use crate::common::menu::{
    items::nested::role_count,
    look::{Scope, danger, icon, label, muted},
};

fn voice(app: &Application, place: &str) -> bool {
    app.state
        .rooms
        .iter()
        .any(|room| room.id == place && room.voice)
}

fn room_name(app: &Application, place: &str) -> String {
    app.state
        .rooms
        .iter()
        .find(|room| room.id == place)
        .map(|room| room.name.clone())
        .unwrap_or_default()
}

fn words(app: &Application, place: &str, scope: Scope, choice: MenuChoice) -> Option<SharedString> {
    match choice {
        MenuChoice::ChannelMute => {
            Some(mute_label(muted(app, place, scope), scope == Scope::Category).into())
        }
        MenuChoice::Mute | MenuChoice::Unmute if scope != Scope::Group => {
            let name = room_name(app, place);
            let key = if choice == MenuChoice::Mute {
                "place_menus.mute_person"
            } else {
                "place_menus.unmute_person"
            };
            Some(i18n::fill(tr(key), &[&name]).into())
        }
        MenuChoice::Roles if role_count(app, place) == 1 => Some(tr("person_menu.role").into()),
        MenuChoice::MarkRead if app.state.is_folder(place) => {
            Some(tr("place_menus.mark_folder_as_read").into())
        }
        MenuChoice::CreateChannel if voice(app, place) => {
            Some(tr("place_menus.create_voice_channel").into())
        }
        MenuChoice::Kick | MenuChoice::Ban if scope == Scope::Person => {
            let key = if choice == MenuChoice::Kick {
                "person_menu.kick"
            } else {
                "person_menu.ban"
            };
            let person = app.state.person(place)?;
            let name = person.username.unwrap_or(person.name);
            Some(i18n::fill(tr(key), &[&name]).into())
        }
        _ => label(choice, scope).map(SharedString::from),
    }
}

pub(super) fn labelled(
    app: &Application,
    place: &str,
    scope: Scope,
    choice: MenuChoice,
    id: SharedString,
) -> Option<MenuItem> {
    let words = words(app, place, scope, choice)?;
    let mention = format!("@{}", room_name(app, place));
    let named = matches!(choice, MenuChoice::Mute | MenuChoice::Unmute);
    let strong = named
        .then(|| words.rfind(&mention))
        .flatten()
        .map(|start| start..start + mention.len());
    let mut item = MenuItem::new(id, words);
    if let Some(part) = strong {
        item = item.strong(part);
    }
    if let Some(icon) = icon(choice, scope) {
        item = item.icon(icon);
    }
    if choice == MenuChoice::AddNote {
        item = item.sublabel(tr("person_menu.only_visible_to_you"));
    }
    Some(if danger(choice) { item.danger() } else { item })
}
