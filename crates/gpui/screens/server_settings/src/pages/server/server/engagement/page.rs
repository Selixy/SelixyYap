use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{
        AFK_TIMEOUTS, Action, EngagementPage, ServerSettings, SettingsChoice, SettingsToggle,
    },
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use super::{
    channels::{channel_select, text_channel_select},
    words::{SYSTEM_MESSAGES, TIMEOUTS},
};
use crate::common::{
    Choice, Pick, Toggle, Ui, group, layer, line, note, radio, section_title, select, setting_row,
};

const SELECT_WIDTH: f32 = 222.0;

fn section(
    ui: Ui<'_>,
    words: &'static str,
    about: &'static str,
    rows: Vec<AnyElement>,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XXS))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(metrics::SPACE_XXS))
                .child(section_title(ui, tr(words)))
                .child(note(ui, tr(about))),
        )
        .child(div().flex().flex_col().children(rows))
        .into_any_element()
}

fn system_group(ui: Ui<'_>, core: &ServerSettings, page: &EngagementPage) -> Vec<AnyElement> {
    let text = ui.app.settings_channels(&core.server, false);
    let shown = (
        tr("server_settings.profile.no_system_messages"),
        text.as_slice(),
        page.system_channel.as_deref(),
    );
    let channel = (!core.saving).then(|| {
        text_channel_select(
            ui,
            "server-system-channel",
            (shown, &core.server),
            SettingsChoice::SystemChannel,
        )
    });
    let drop = channel.unwrap_or_else(|| select(ui, "server-system-channel", "", Vec::new()));
    let about = tr("server_settings.profile.this_is_the_channel_we_send_system_event");
    let sends = page.system_channel.is_some() && !core.saving;
    let mut parts = Vec::new();
    for (index, (bit, words)) in SYSTEM_MESSAGES.into_iter().enumerate() {
        let press = sends.then(|| {
            ui.handle
                .send(move || Action::ToggleServerSetting(SettingsToggle::SystemMessage(bit)))
        });
        parts.push(Toggle::new(tr(words), page.sends(bit)).row(
            ui,
            ("server-system", index),
            press,
        ));
    }
    parts.push(setting_row(
        ui,
        tr("server_settings.profile.system_messages_channel"),
        vec![note(ui, about).into_any_element()],
        Some(div().w(px(SELECT_WIDTH)).child(drop).into_any_element()),
    ));
    parts
}

fn notifications(ui: Ui<'_>, page: &EngagementPage) -> AnyElement {
    let words = [
        tr("server_settings.profile.all_messages"),
        tr("common.only_mentions"),
    ];
    let current = usize::from(page.default_notifications.min(1));
    let mut cards = div().flex().flex_col().gap(px(metrics::SPACE_XS)).w_full();
    for (index, title) in words.into_iter().enumerate() {
        let shown = Choice {
            title: title.into(),
            about: None,
            colour: None,
            chosen: index == current,
        };
        let press = ui
            .handle
            .send(move || Action::ChooseServerSetting(SettingsChoice::Notifications(index as u8)));
        cards = cards.child(radio(
            ui,
            ("server-notifications", index),
            shown,
            Some(press),
        ));
    }
    group(
        ui,
        tr("server_settings.profile.default_notification_settings"),
        Some(tr("server_settings.profile.this_will_determine_whether_members_who").into()),
        div()
            .flex()
            .flex_col()
            .gap(px(metrics::SPACE_XS))
            .child(cards)
            .child(note(
                ui,
                tr("server_settings.engagement.we_strongly_recommend_mentions_only"),
            ))
            .into_any_element(),
    )
}

fn inactive(ui: Ui<'_>, core: &ServerSettings, page: &EngagementPage) -> AnyElement {
    let voice = ui.app.settings_channels(&core.server, true);
    let shown = (
        tr("server_settings.profile.no_inactive_channel"),
        voice.as_slice(),
        page.afk_channel.as_deref(),
    );
    let channel = if core.saving {
        select(ui, "server-afk-channel", "", Vec::new())
    } else {
        channel_select(ui, "server-afk-channel", shown, SettingsChoice::AfkChannel)
    };
    let current = AFK_TIMEOUTS
        .iter()
        .position(|seconds| *seconds == page.afk_timeout)
        .unwrap_or(1);
    let timeouts = if core.saving || page.afk_channel.is_none() {
        Vec::new()
    } else {
        TIMEOUTS
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let press = ui.handle.send(move || {
                    Action::ChooseServerSetting(SettingsChoice::AfkTimeout(AFK_TIMEOUTS[index]))
                });
                Pick::new(tr(name), press).chosen(index == current)
            })
            .collect()
    };
    let timeout = select(ui, "server-afk-timeout", tr(TIMEOUTS[current]), timeouts);
    let both = line()
        .items_start()
        .gap(px(metrics::SPACE_MD))
        .child(div().flex_1().child(group(
            ui,
            tr("server_settings.profile.inactive_channel"),
            None,
            channel,
        )))
        .child(div().flex_1().child(group(
            ui,
            tr("server_settings.engagement.inactive_timeout"),
            None,
            timeout,
        )));
    div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .child(both)
        .child(note(
            ui,
            tr("server_settings.profile.automatically_move_members_to_this_chann"),
        ))
        .into_any_element()
}

pub(crate) fn engagement_page(
    ui: Ui<'_>,
    core: &ServerSettings,
    page: &EngagementPage,
) -> AnyElement {
    let system = section(
        ui,
        "server_settings.engagement.system_messages",
        "server_settings.engagement.configure_system_event_messages",
        system_group(ui, core, page),
    );
    layer()
        .head(ui, tr("common.engagement"))
        .about(ui, tr("server_settings.engagement.keep_your_server_active"))
        .child(system)
        .child(notifications(ui, page))
        .child(inactive(ui, core, page))
        .into_any_element()
}
