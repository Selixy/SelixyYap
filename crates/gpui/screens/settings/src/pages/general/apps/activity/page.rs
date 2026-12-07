use gpui::{AnyElement, IntoElement};
use selixyyap_core::{application::Action, i18n::tr, selixyyap_discord::privacy::Change};

use super::{joining::joining_section, servers::servers_rows, sharing::choices};
use crate::{
    common::{Toggle, Ui, note, page_section, related_block},
    pages::Section,
};

pub(super) fn change(
    ui: Ui<'_>,
    change: Change,
) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
    ui.handle
        .send(move || Action::ChangePrivacy(change.clone()))
}

fn what(ui: Ui<'_>) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let privacy = &state.discord_privacy;
    let (shown, online, live) = (
        state.discord_show_game,
        privacy.notify_online(),
        privacy.notify_go_live(),
    );
    let rows = vec![
        Toggle::new(tr("settings.activity.share_my_activity"), shown)
            .about(tr(
                "settings.activity.share_activity_information_from_games_an",
            ))
            .row(
                ui,
                "share-activity",
                Some(ui.handle.send(move || Action::ShowGame(!shown))),
            ),
        Toggle::new(tr("settings.activity.share_when_i_come_online"), online)
            .about(tr(
                "settings.activity.allow_friends_to_receive_a_push_notifica",
            ))
            .row(
                ui,
                "share-online",
                Some(change(ui, Change::NotifyOnline(!online))),
            ),
        Toggle::new(tr("settings.activity.share_when_i_start_streaming"), live)
            .about(tr(
                "settings.activity.allow_members_that_you_interact_with_the",
            ))
            .row(
                ui,
                "share-live",
                Some(change(ui, Change::NotifyGoLive(!live))),
            ),
    ];
    page_section(ui, tr("settings.activity.what_activity_i_share"), rows)
}

fn whereto(ui: Ui<'_>) -> AnyElement {
    let state = ui.handle.session().read(ui.cx).state();
    let mut rows = vec![choices(ui, state.discord_privacy.sharing())];
    if !state.discord_show_game {
        rows.push(
            note(
                ui,
                tr("settings.activity.server_settings_ignored_when_not_sharing"),
            )
            .into_any_element(),
        );
    }
    rows.extend(servers_rows(ui));
    rows.push(related_block(
        ui,
        "activity-related-privacy",
        (
            Section::DataPrivacy.icon(),
            Section::DataPrivacy.title().into(),
            tr("settings.activity.data_privacy_about").into(),
        ),
        ui.handle
            .act(|screen, _, cx| screen.select(Section::DataPrivacy, cx)),
    ));
    page_section(ui, tr("settings.activity.where_i_share_activity"), rows)
}

pub(crate) fn activity_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![what(ui), whereto(ui), joining_section(ui)]
}
