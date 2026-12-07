use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSettingsScreen},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, metrics};

use crate::common::{Ui, button, label, line};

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
