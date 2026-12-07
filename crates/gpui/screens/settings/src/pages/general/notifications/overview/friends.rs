use gpui::{AnyElement, FontWeight, IntoElement, Styled, px};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::{notices::Notice, privacy::Change},
};
use selixyyap_gpui_kit::metrics;

use super::reactions::reaction_row;
use crate::common::{Toggle, Ui, setting_label};

const NOTICES: [(Notice, &str, &str); 5] = [
    (
        Notice::GoLive,
        "toggle-notify-go-live",
        "settings.notifications.people_i_know_go_live",
    ),
    (
        Notice::FriendAnniversary,
        "toggle-notify-anniversary",
        "settings.notifications.friendship_anniversary",
    ),
    (
        Notice::FriendOnline,
        "toggle-notify-online",
        "settings.notifications.friends_come_online",
    ),
    (
        Notice::UpcomingEvent,
        "toggle-notify-event",
        "settings.notifications.upcoming_event",
    ),
    (
        Notice::ProfileUpdates,
        "toggle-notify-profile",
        "settings.notifications.friends_update_profile",
    ),
];

fn notice_row(ui: Ui<'_>, (notice, id, label): (Notice, &'static str, &'static str)) -> AnyElement {
    let on = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .discord_privacy
        .notice(notice);
    let press = ui
        .handle
        .send(move || Action::ChangePrivacy(Change::Notice(notice, !on)));
    Toggle::new(tr(label), on).row(ui, id, Some(press))
}

pub(in crate::pages::general::notifications) fn friend_rows(ui: Ui<'_>) -> Vec<AnyElement> {
    let heading = setting_label(ui, tr("settings.notifications.send_me_a_notification_when"))
        .font_weight(FontWeight::SEMIBOLD)
        .pt(px(metrics::SPACE_XS))
        .pb(px(metrics::SPACE_XXS));
    let mut rows = vec![heading.into_any_element()];
    rows.extend(NOTICES.into_iter().map(|notice| notice_row(ui, notice)));
    rows.push(reaction_row(ui));
    rows
}
