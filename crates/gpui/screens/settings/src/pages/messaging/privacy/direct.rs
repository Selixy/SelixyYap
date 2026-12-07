use gpui::{AnyElement, IntoElement, ParentElement, SharedString, Styled, px};
use selixyyap_core::{
    application::{Action, AppState},
    discord::parse_server,
    i18n::{fill, tr},
    selixyyap_discord::privacy::{Change, Privacy, Scope},
};
use selixyyap_gpui_kit::metrics;

use crate::common::{Pick, Toggle, Ui, note, page_section, select, stack};

fn guilds(state: &AppState) -> Vec<(String, String)> {
    state
        .servers
        .iter()
        .filter_map(|server| {
            parse_server(&server.id).map(|guild| (guild.to_owned(), server.name.clone()))
        })
        .collect()
}

fn customised(privacy: &Privacy, guilds: &[(String, String)]) -> usize {
    guilds
        .iter()
        .filter(|(guild, _)| {
            privacy.dms_allowed(Some(guild)) != privacy.dms_allowed(None)
                || privacy.message_requests(Some(guild)) != privacy.message_requests(None)
        })
        .count()
}

fn picker(ui: Ui<'_>, guilds: &[(String, String)]) -> AnyElement {
    let current = ui.screen.dm_scope.clone();
    let shown = guilds
        .iter()
        .find(|(guild, _)| Some(guild) == current.as_ref())
        .map_or_else(
            || SharedString::from(tr("settings.messaging.all_servers")),
            |(_, name)| SharedString::from(name.clone()),
        );
    let mut picks = vec![
        Pick::new(
            tr("settings.messaging.all_servers"),
            ui.handle.act(|screen, _, _| screen.dm_scope = None),
        )
        .chosen(current.is_none()),
    ];
    picks.extend(guilds.iter().map(|(guild, name)| {
        let id = guild.clone();
        Pick::new(
            name.clone(),
            ui.handle
                .act(move |screen, _, _| screen.dm_scope = Some(id.clone())),
        )
        .chosen(current.as_ref() == Some(guild))
    }));
    select(ui, "dm-scope", shown, picks)
}

fn toggles(ui: Ui<'_>, privacy: &Privacy, scope: Option<String>) -> Vec<AnyElement> {
    let server = scope.as_deref();
    let allowed = privacy.dms_allowed(server);
    let requests = privacy.message_requests(server);
    let target = move || match scope.clone() {
        Some(guild) => Scope::Server(guild),
        None => Scope::All(None),
    };
    let dms = target.clone();
    let asks = target;
    vec![
        Toggle::new(tr("common.direct_messages_2"), allowed)
            .about(tr("settings.messaging.allow_dms_from_other_server_members"))
            .row(
                ui,
                "toggle-direct-messages",
                Some(ui.handle.send(move || {
                    Action::ChangePrivacy(Change::DirectMessages(dms(), !allowed))
                })),
            ),
        Toggle::new(tr("settings.messaging.message_requests_2"), requests)
            .about(tr(
                "settings.messaging.filter_messages_from_server_members_you",
            ))
            .row(
                ui,
                "toggle-message-requests",
                allowed.then(|| {
                    ui.handle.send(move || {
                        Action::ChangePrivacy(Change::MessageRequests(asks(), !requests))
                    })
                }),
            ),
    ]
}

pub(crate) fn direct_section(ui: Ui<'_>) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let guilds = guilds(state);
    let count = customised(&state.discord_privacy, &guilds);
    let mut head = stack()
        .gap(px(metrics::SPACE_XS))
        .child(picker(ui, &guilds));
    if count > 0 {
        let words = if count == 1 {
            tr("settings.messaging.custom_dm_permissions_one")
        } else {
            tr("settings.messaging.custom_dm_permissions_other")
        };
        head = head.child(note(ui, fill(words, &[&count])));
    }
    let mut rows = vec![head.into_any_element()];
    rows.extend(toggles(
        ui,
        &state.discord_privacy,
        ui.screen.dm_scope.clone(),
    ));
    page_section(
        ui,
        tr("settings.messaging.direct_message_dm_permissions"),
        rows,
    )
}
