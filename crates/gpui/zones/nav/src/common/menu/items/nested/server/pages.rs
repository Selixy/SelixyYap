// The second menu of « Paramètres du serveur »: the pages of the server's settings.
use gpui::{Entity, SharedString};
use selixyyap_core::application::{Action, Application};
use selixyyap_gpui_kit::MenuItem;
use selixyyap_gpui_session::Session;
use selixyyap_server_settings::section_label;

use crate::common::menu::act::dispatch;

pub(in crate::common::menu::items) fn settings_pages(
    id: &str,
    session: &Entity<Session>,
    app: &Application,
    place: &str,
) -> Vec<MenuItem> {
    app.settings_sections(place)
        .into_iter()
        .map(|section| {
            let (session, server) = (session.clone(), place.to_owned());
            MenuItem::new(
                SharedString::from(format!("{id}-{section:?}")),
                section_label(section),
            )
            .on_click(move |_, _, cx| {
                dispatch(&session, Action::OpenServerSettings(server.clone()), cx);
                dispatch(&session, Action::ServerSettingsSection(section), cx);
            })
        })
        .collect()
}
