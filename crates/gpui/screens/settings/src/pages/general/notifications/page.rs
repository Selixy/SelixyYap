use gpui::AnyElement;
use selixyyap_core::i18n::tr;

use super::{
    overview::friend_rows,
    sounds::notification_sounds,
    tail::{advanced_section, email_section},
};
use crate::common::{Toggle, Ui, page_section};

fn desktop(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let on = session
        .read(ui.cx)
        .layout()
        .prefs
        .notifications
        .unwrap_or(true);
    Toggle::new(
        tr("settings.notifications.enable_desktop_notifications"),
        on,
    )
    .about(tr("settings.notifications.desktop_notifications_hint"))
    .row(
        ui,
        "toggle-desktop-notifications",
        Some(ui.handle.store("notifications", !on, |layout, _| {
            let cur = layout.prefs.notifications.unwrap_or(true);
            layout.prefs.notifications = Some(!cur);
        })),
    )
}

fn badge(ui: Ui<'_>) -> AnyElement {
    let session = ui.handle.session();
    let shown = !session.read(ui.cx).layout().prefs.disable_unread_badge;
    Toggle::new(
        tr("settings.notifications.enable_unread_message_badge"),
        shown,
    )
    .about(tr(
        "settings.notifications.shows_a_red_badge_on_the_app_icon_when_y",
    ))
    .row(
        ui,
        "toggle-unread-badge",
        Some(ui.handle.store("disable_unread_badge", shown, |layout, _| {
            layout.prefs.disable_unread_badge = !layout.prefs.disable_unread_badge;
        })),
    )
}

fn overview(ui: Ui<'_>) -> Vec<AnyElement> {
    let mut rows = vec![desktop(ui)];
    rows.extend(friend_rows(ui));
    rows
}

pub(crate) fn notifications_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![
        page_section(ui, tr("common.overview"), overview(ui)),
        page_section(ui, tr("common.sounds"), notification_sounds(ui)),
        page_section(ui, tr("settings.notifications.badges"), vec![badge(ui)]),
        email_section(ui),
        advanced_section(ui),
    ]
}
