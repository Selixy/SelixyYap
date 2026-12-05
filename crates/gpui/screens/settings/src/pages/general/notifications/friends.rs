use gpui::{AnyElement, IntoElement};
use selixyyap_core::{application::Action, i18n::tr, selixyyap_discord::privacy::Change};

use crate::common::{Toggle, Ui, setting_label};

pub(super) fn friend_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let privacy = &ui.handle.session().read(ui.cx).state().discord_privacy;
    let (live, online) = (privacy.notify_go_live(), privacy.notify_online());
    let send = move |change: Change| {
        ui.handle
            .send(move || Action::ChangePrivacy(change.clone()))
    };
    vec![
        setting_label(ui, tr("settings.notifications.send_me_a_notification_when"))
            .into_any_element(),
        Toggle::new(tr("settings.notifications.people_i_know_go_live"), live).row(
            ui,
            "toggle-notify-go-live",
            Some(send(Change::NotifyGoLive(!live))),
        ),
        Toggle::new(tr("settings.notifications.friends_come_online"), online).row(
            ui,
            "toggle-notify-online",
            Some(send(Change::NotifyOnline(!online))),
        ),
    ]
}
