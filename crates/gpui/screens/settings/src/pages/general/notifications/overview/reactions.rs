use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::Action,
    i18n::tr,
    selixyyap_discord::{notices::Reactions, privacy::Change},
};
use selixyyap_gpui_kit::metrics;

use crate::common::{NOTICE_SELECT_WIDTH, Pick, Ui, select, setting_label};

const CHOICES: [(Reactions, &str); 3] = [
    (Reactions::All, "server_settings.profile.all_messages"),
    (
        Reactions::DirectMessages,
        "settings.notifications.only_direct_messages",
    ),
    (Reactions::Never, "common.never"),
];

pub(super) fn reaction_row(ui: Ui<'_>) -> AnyElement {
    let current = ui
        .handle
        .session()
        .read(ui.cx)
        .state()
        .discord_privacy
        .reaction_notices();
    let shown = CHOICES
        .iter()
        .find(|(which, _)| *which == current)
        .map_or("", |(_, key)| tr(key));
    let picks = CHOICES
        .iter()
        .map(|&(which, key)| {
            let send = ui
                .handle
                .send(move || Action::ChangePrivacy(Change::ReactionNotices(which)));
            Pick::new(tr(key), send).chosen(which == current)
        })
        .collect();
    div()
        .flex()
        .items_center()
        .justify_between()
        .pt(px(metrics::SPACE_SM))
        .pb(px(metrics::SPACE_XS))
        .child(setting_label(
            ui,
            tr("settings.notifications.someone_reacts"),
        ))
        .child(
            div()
                .w(px(NOTICE_SELECT_WIDTH))
                .child(select(ui, "reaction-notices", shown, picks)),
        )
        .into_any_element()
}
