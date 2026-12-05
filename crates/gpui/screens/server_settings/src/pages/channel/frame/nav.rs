use gpui::AnyElement;
use selixyyap_core::{
    application::{Action, ChannelInput, ChannelSection, ChannelSettingsScreen},
    chat::ChannelKind,
    i18n::tr,
};
use selixyyap_gpui_kit::Icon;

use crate::common::{Ui, nav_heading, nav_line, nav_page_with};

pub(super) fn channel_nav(
    ui: Ui<'_>,
    core: &ChannelSettingsScreen,
    label: &str,
) -> Vec<AnyElement> {
    let mut nav = vec![nav_heading(
        ui,
        format!("# {}", label.trim_start_matches('#')),
    )];
    let online = ui.app.state.discord_online;
    let sections = if online {
        ui.app.channel_sections(&core.room)
    } else {
        Vec::new()
    };
    for (index, section) in sections.into_iter().enumerate() {
        let (words, icon) = match section {
            ChannelSection::Overview => (tr("common.overview"), Icon::CircleInfoFilled),
            ChannelSection::Permissions => (tr("common.permissions"), Icon::Hash),
        };
        let press = ui.handle.act(move |screen, _, cx| {
            let input = ChannelInput::Section(section);
            screen.dispatch(Action::ChannelSettings(input), cx);
        });
        let page = (words, core.section == section, false);
        nav.push(nav_page_with(
            ui,
            ("channel-nav", index),
            page,
            Some(icon),
            press,
        ));
    }
    if online && ui.app.may_delete_channel(&core.room) {
        let words = if core.kind == ChannelKind::Category {
            tr("channel_settings.delete_category")
        } else {
            tr("channel_settings.delete_channel")
        };
        let press = ui
            .handle
            .send(|| Action::ChannelSettings(ChannelInput::Delete));
        nav.push(nav_line());
        nav.push(nav_page_with(
            ui,
            "channel-delete",
            (words, false, true),
            Some(Icon::Trash2),
            press,
        ));
    }
    nav
}
