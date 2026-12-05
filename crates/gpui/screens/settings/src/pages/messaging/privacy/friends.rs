use gpui::{AnyElement, IntoElement};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::privacy::{Change, EVERYONE, MUTUAL_FRIENDS, MUTUAL_GUILDS},
};
use selixyyap_settings::{everyone, with_source};

use crate::common::{Toggle, Ui, page_section_about, setting_label};

fn source(
    ui: Ui<'_>,
    (id, label, about): (&'static str, &'static str, Option<&'static str>),
    (on, flags): (bool, u32),
) -> AnyElement {
    let toggle = Toggle::new(label, on);
    let toggle = match about {
        Some(about) => toggle.about(about),
        None => toggle,
    };
    toggle.row(
        ui,
        id,
        Some(
            ui.handle
                .send(move || Action::ChangePrivacy(Change::FriendSources(flags))),
        ),
    )
}

pub(crate) fn friends_section(ui: Ui<'_>) -> AnyElement {
    let flags = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .discord_privacy
        .friend_sources();
    let all = flags & EVERYONE == EVERYONE;
    let friends = flags & MUTUAL_FRIENDS != 0;
    let servers = flags & MUTUAL_GUILDS != 0;
    let rows = vec![
        setting_label(ui, tr("settings.messaging.allow_friend_requests_from")).into_any_element(),
        source(
            ui,
            ("friends-everyone", tr("settings.messaging.everyone"), None),
            (all, everyone(!all)),
        ),
        source(
            ui,
            (
                "friends-of-friends",
                tr("settings.messaging.friend_of_friends"),
                None,
            ),
            (friends, with_source(flags, MUTUAL_FRIENDS, !friends)),
        ),
        source(
            ui,
            (
                "friends-servers",
                tr("settings.messaging.server_members"),
                Some(tr(
                    "settings.messaging.server_members_can_only_send_you_friend",
                )),
            ),
            (servers, with_source(flags, MUTUAL_GUILDS, !servers)),
        ),
    ];
    page_section_about(
        ui,
        tr("settings.messaging.friend_request_permissions"),
        tr("settings.messaging.control_who_can_send_you_friend_requests"),
        rows,
    )
}
