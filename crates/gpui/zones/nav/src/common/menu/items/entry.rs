// One entry of a menu: its words, its icon and what a click does.
use gpui::{Entity, SharedString};
use selixyyap_core::{
    application::{Action, Application, MenuChoice},
    chat::{Muting, NotificationChange},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;
use selixyyap_notify::{level_name, mute_label};

use super::{
    build::offered,
    click::{changing, direct_mute, notify, send},
    nested::{invitable, roles, submenu},
};
use crate::common::menu::{
    act::perform,
    look::{Scope, danger, icon, label, level_of, levels, mute_times, muted},
};

const MENU_ID: &str = "nav-menu";

fn words(app: &Application, place: &str, scope: Scope, choice: MenuChoice) -> Option<SharedString> {
    match choice {
        MenuChoice::ChannelMute => {
            Some(mute_label(muted(app, place, scope), scope == Scope::Category).into())
        }
        MenuChoice::Mute | MenuChoice::Unmute => {
            let name = app
                .state
                .rooms
                .iter()
                .find(|room| room.id == place)
                .map(|room| room.name.clone())
                .unwrap_or_default();
            let key = if choice == MenuChoice::Mute {
                "place_menus.mute_person"
            } else {
                "place_menus.unmute_person"
            };
            Some(i18n::fill(tr(key), &[&name]).into())
        }
        _ => label(choice, scope).map(SharedString::from),
    }
}

pub(super) fn entry(
    session: &Entity<Session>,
    app: &Application,
    place: &str,
    scope: Scope,
    choice: MenuChoice,
) -> Option<MenuItem> {
    let id = SharedString::from(format!("{MENU_ID}-{choice:?}"));
    let mut item = MenuItem::new(id.clone(), words(app, place, scope, choice)?);
    if let Some(icon) = icon(choice, scope) {
        item = item.icon(icon);
    }
    if danger(choice) {
        item = item.danger();
    }
    let hidden = app
        .server_notifications(place)
        .is_some_and(|known| known.hide_muted);
    let all = app
        .server_notifications(place)
        .is_some_and(|known| known.show_all == Some(true));
    let off = NotificationChange::Mute(Muting::Off);
    Some(match choice {
        MenuChoice::MarkRead if !offered(app, place, scope).contains(&choice) => {
            item.disabled(true)
        }
        MenuChoice::MuteServer | MenuChoice::ChannelMute if !muted(app, place, scope) => {
            item.children(submenu(&id, mute_times(), session, place, notify))
        }
        MenuChoice::UnmuteServer | MenuChoice::ChannelMute => {
            item.on_click(changing(session, place, off, notify))
        }
        MenuChoice::Mute => item.children(submenu(&id, mute_times(), session, place, direct_mute)),
        MenuChoice::InviteToServer => item.children(invitable(&id, session, app, place)),
        MenuChoice::Roles => item.children(roles(&id, session, app, place)),
        MenuChoice::ChannelNotifications | MenuChoice::ServerNotifications => {
            let item = match level_of(app, place, scope) {
                Some(level) => item.sublabel(SharedString::from(level_name(level))),
                None => item,
            };
            item.children(submenu(
                &id,
                levels(app, place, scope),
                session,
                place,
                notify,
            ))
        }
        MenuChoice::HideMuted => item.checked(hidden).on_click(changing(
            session,
            place,
            NotificationChange::HideMuted(!hidden),
            notify,
        )),
        MenuChoice::ShowAllChannels => {
            let server = place.to_owned();
            item.checked(all)
                .on_click(send(session, move || Action::ShowAllChannels {
                    server: server.clone(),
                    show: !all,
                }))
        }
        _ => {
            let (session, place) = (session.clone(), place.to_owned());
            item.on_click(move |_, _, cx| perform(&session, &place, choice, cx))
        }
    })
}
