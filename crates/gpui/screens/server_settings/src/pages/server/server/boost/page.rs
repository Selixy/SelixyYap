use gpui::AnyElement;
use gpui::IntoElement;
use selixyyap_core::{
    application::{Action, BoostPage, ServerSettings, SettingsToggle},
    chat::ServerPicture,
    i18n::tr,
    links::{INVITE_BACKGROUND_HELP, SERVER_BANNER_HELP},
};

use super::background::{Background, background};
use crate::common::{Toggle, Ui, layer};

pub(crate) fn boost_page(ui: Ui<'_>, core: &ServerSettings, page: &BoostPage) -> AnyElement {
    let press = (!core.saving).then(|| {
        ui.handle
            .send(|| Action::ToggleServerSetting(SettingsToggle::ProgressBar))
    });
    let bar = Toggle::new(
        tr("server_settings.profile.show_boost_progress_bar"),
        page.progress_bar,
    )
    .about(tr(
        "server_settings.profile.this_progress_bar_will_display_in_your_c",
    ))
    .row(ui, "boost-progress", press);
    let banner = Background {
        kind: ServerPicture::Banner,
        level: 2,
        heading: tr("server_settings.profile.server_banner_background"),
        about: tr("server_settings.boost.banner_shown_above_channel_list"),
        words: tr("server_settings.profile.the_recommended_minimum_size_is_960x540"),
        help: ("boost-banner-help", SERVER_BANNER_HELP),
    };
    let splash = Background {
        kind: ServerPicture::Splash,
        level: 1,
        heading: tr("server_settings.profile.server_invite_background"),
        about: tr("server_settings.boost.invite_background_shown_when_viewed"),
        words: tr("server_settings.profile.servers_who_reach_boosting_level_1_and_a"),
        help: ("boost-splash-help", INVITE_BACKGROUND_HELP),
    };
    layer()
        .head(ui, tr("common.boost_perks"))
        .child(bar)
        .child(background(ui, core, page, banner))
        .child(background(ui, core, page, splash))
        .into_any_element()
}
