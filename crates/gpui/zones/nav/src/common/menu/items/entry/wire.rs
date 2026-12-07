// What a menu entry does: its submenu, its state or the action a click sends.
use gpui::{Entity, SharedString};
use selixyyap_core::{
    application::{Action, Application, MenuChoice},
    chat::{Muting, NotificationChange},
};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;
use selixyyap_notify::level_name;

use super::label::labelled;
use crate::common::menu::{
    MENU_ID,
    items::{
        build::offered,
        click::{changing, direct_mute, notify, performing, send},
        nested::{destinations, invitable, roles, server_info, settings_pages, submenu},
    },
    look::{Scope, levels, mute_times, muted, shown_level},
};

pub(in crate::common::menu::items) fn entry(
    session: &Entity<Session>,
    app: &Application,
    place: &str,
    scope: Scope,
    choice: MenuChoice,
) -> Option<MenuItem> {
    let id = SharedString::from(format!("{MENU_ID}-{choice:?}"));
    let item = labelled(app, place, scope, choice, id.clone())?;
    Some(match choice {
        MenuChoice::MarkRead if !offered(app, place, scope).contains(&choice) => {
            item.disabled(true)
        }
        MenuChoice::InviteToServer => item.children(invitable(&id, session, app, place)),
        MenuChoice::Roles => {
            let rows = roles(&id, session, app, place);
            if rows.is_empty() {
                return None;
            }
            item.children(rows)
        }
        MenuChoice::MoveRailTile => item.children(destinations(&id, session, app, place)),
        MenuChoice::CopyId if matches!(scope, Scope::Server | Scope::Header) => {
            item.children(server_info(&id, app, place))
        }
        MenuChoice::ServerSettings if scope == Scope::Server => item
            .on_click(performing(session, place, choice))
            .children(settings_pages(&id, session, app, place)),
        _ => notifying(session, app, place, scope, choice, &id, item),
    })
}

fn notifying(
    session: &Entity<Session>,
    app: &Application,
    place: &str,
    scope: Scope,
    choice: MenuChoice,
    id: &SharedString,
    item: MenuItem,
) -> MenuItem {
    match choice {
        MenuChoice::MuteServer | MenuChoice::ChannelMute if !muted(app, place, scope) => {
            item.children(submenu(id, mute_times(), session, place, notify))
        }
        MenuChoice::UnmuteServer | MenuChoice::ChannelMute => {
            let off = NotificationChange::Mute(Muting::Off);
            item.on_click(changing(session, place, off, notify))
        }
        MenuChoice::Mute => item.children(submenu(id, mute_times(), session, place, direct_mute)),
        MenuChoice::ChannelNotifications | MenuChoice::ServerNotifications => {
            let item = match shown_level(app, place, scope) {
                Some(level) => item.sublabel(SharedString::from(level_name(level))),
                None => item,
            };
            let rows = submenu(id, levels(app, place, scope), session, place, notify);
            item.children(rows)
        }
        _ => switching(session, app, place, choice, item),
    }
}

fn switching(
    session: &Entity<Session>,
    app: &Application,
    place: &str,
    choice: MenuChoice,
    item: MenuItem,
) -> MenuItem {
    let known = app.server_notifications(place);
    match choice {
        MenuChoice::HideMuted => {
            let hidden = known.as_ref().is_some_and(|known| known.hide_muted);
            let change = NotificationChange::HideMuted(!hidden);
            item.checked(hidden)
                .on_click(changing(session, place, change, notify))
        }
        MenuChoice::ShowAllChannels => {
            let all = known
                .as_ref()
                .is_some_and(|known| known.show_all == Some(true));
            let server = place.to_owned();
            item.checked(all)
                .on_click(send(session, move || Action::ShowAllChannels {
                    server: server.clone(),
                    show: !all,
                }))
        }
        _ => item.on_click(performing(session, place, choice)),
    }
}
