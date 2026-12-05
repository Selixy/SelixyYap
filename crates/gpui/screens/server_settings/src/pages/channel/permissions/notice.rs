use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, metrics};

use crate::common::{Toggle, Ui, button, label, line};

fn card(ui: Ui<'_>) -> gpui::Div {
    div()
        .w_full()
        .p(px(metrics::SPACE_SM))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ui.ink(|theme| theme.raised))
}

pub(super) fn sync_notice(
    ui: Ui<'_>,
    core: &ChannelSettingsScreen,
    ready: bool,
) -> Option<AnyElement> {
    let (_, name) = ui.app.sync_category(&core.room)?;
    let synced = ui.app.synced(&core.room);
    let state = if synced {
        tr("channel_settings.permissions_synced_with_category")
    } else {
        tr("channel_settings.permissions_not_synced_with_category")
    };
    let sync = (!synced).then(|| {
        button(
            "channel-sync",
            tr("channel_settings.sync_now"),
            ButtonKind::Primary,
            ready.then(|| {
                ui.handle
                    .send(|| Action::ChannelSettings(ChannelInput::Sync))
            }),
        )
    });
    let words = label(ui, format!("{state}{name}")).flex_1();
    Some(
        card(ui)
            .child(line().child(words).children(sync))
            .into_any_element(),
    )
}

pub(super) fn private_switch(ui: Ui<'_>, core: &ChannelSettingsScreen, ready: bool) -> AnyElement {
    let category = core.kind == ChannelKind::Category;
    let voice = core.kind == ChannelKind::Voice;
    let access: u64 = if voice {
        (1 << 10) | (1 << 20)
    } else {
        1 << 10
    };
    let private = core.permissions.private(access);
    let rules = ui.app.overwrite_rules(&core.room);
    let locked = (0..64).any(|bit| access & (1u64 << bit) != 0 && rules.locked(bit));
    let (words, about) = if category {
        (
            tr("channel_settings.private_category"),
            tr("channel_settings.by_making_a_category_private_only_select"),
        )
    } else if voice {
        (
            tr("channel_settings.private_channel"),
            tr("channel_settings.by_making_a_channel_private_only_select_2"),
        )
    } else {
        (
            tr("channel_settings.private_channel"),
            tr("channel_settings.by_making_a_channel_private_only_select"),
        )
    };
    let mut switch = Toggle::new(words, private).about(about);
    if locked {
        switch = switch.locked(tr("common.you_cannot_modify_this_permission_becaus"));
    }
    let press = (ready && !locked).then(|| {
        ui.handle
            .send(move || Action::ChannelSettings(ChannelInput::Private(!private)))
    });
    card(ui)
        .child(switch.row(ui, "channel-private", press))
        .into_any_element()
}
