use gpui::{App, Entity, SharedString};
use selixyyap_core::{application::Action, i18n::tr};
use selixyyap_gpui_kit::{Icon, Menu, MenuItem};
use selixyyap_gpui_session::Session;

use super::dispatch;

pub(crate) fn events_menu(
    mut menu: Menu,
    session: &Entity<Session>,
    server: &str,
    cx: &App,
) -> Menu {
    let state = session.read(cx).state();
    let events = state
        .servers
        .iter()
        .find(|known| known.id == server)
        .map(|known| known.events.as_slice())
        .unwrap_or_default();
    if events.is_empty() {
        let none = MenuItem::new("nav-events-none", tr("place_menus.no_upcoming_events"));
        return menu.item(none);
    }
    for event in events {
        let (session, guild, id) = (session.clone(), server.to_owned(), event.id.clone());
        let mut item = MenuItem::new(
            SharedString::from(format!("nav-event-{}", event.id)),
            event.name.clone(),
        )
        .icon(Icon::CalendarFilled)
        .on_click(move |_, _, cx| {
            let (guild, event) = (guild.clone(), id.clone());
            dispatch(&session, Action::OpenEventLink { guild, event }, cx);
        });
        if event.active {
            item = item.sublabel(tr("place_menus.happening_now"));
        }
        menu = menu.item(item);
    }
    menu
}
