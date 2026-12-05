use gpui::{AnyElement, IntoElement, ParentElement, Styled, px};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::privacy::{Change, Sharing},
};
use selixyyap_gpui_kit::metrics;

use super::servers::servers_rows;
use crate::common::{Choice, Toggle, Ui, note, page_section, radio, setting_label, stack};

const SHARING: [Sharing; 3] = [
    Sharing::AllServers,
    Sharing::SmallServers,
    Sharing::NoServers,
];

fn sharing_title(sharing: Sharing) -> &'static str {
    match sharing {
        Sharing::AllServers => tr("settings.activity.share_in_all_servers"),
        Sharing::SmallServers => tr("settings.activity.share_in_servers_with_200_or_fewer_membe"),
        Sharing::NoServers => tr("settings.activity.do_not_share_in_any_servers"),
    }
}

fn change(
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

fn choices(ui: Ui<'_>, current: Sharing) -> AnyElement {
    let options = SHARING.iter().enumerate().map(|(index, &sharing)| {
        radio(
            ui,
            ("sharing", index),
            Choice {
                title: sharing_title(sharing).into(),
                about: None,
                colour: None,
                chosen: sharing == current,
            },
            Some(change(ui, Change::ActivityDefault(sharing))),
        )
    });
    stack()
        .gap(px(metrics::SPACE_SM))
        .child(
            stack()
                .gap(px(metrics::SPACE_XXS))
                .child(setting_label(
                    ui,
                    tr("settings.activity.automatically_share_my_activity_when_joi"),
                ))
                .child(note(
                    ui,
                    tr("settings.activity.your_activity_is_always_shared_with_your"),
                )),
        )
        .children(options)
        .into_any_element()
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
    page_section(ui, tr("settings.activity.where_i_share_activity"), rows)
}

pub(crate) fn activity_sections(ui: Ui<'_>) -> Vec<AnyElement> {
    vec![what(ui), whereto(ui)]
}
