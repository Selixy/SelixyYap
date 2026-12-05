use gpui::AnyElement;
use selixyyap_core::{
    application::{Action, OwnershipInput, ServerSettings},
    i18n::tr,
};
use selixyyap_server_settings::{NavRow, nav_rows, section_label};

use selixyyap_core::chat::SettingsSection;
use selixyyap_gpui_kit::Icon;

use crate::common::{Ui, nav_heading, nav_line, nav_page_with};

fn icon(section: SettingsSection) -> Icon {
    match section {
        SettingsSection::Profile => Icon::ServerProfile,
        SettingsSection::Engagement => Icon::Participation,
        SettingsSection::BoostPerks => Icon::Boost,
        SettingsSection::Members => Icon::ServerMembers,
        SettingsSection::Roles => Icon::ServerRoles,
        SettingsSection::Invites => Icon::ServerInvites,
        SettingsSection::Safety => Icon::SafetySetup,
        SettingsSection::AuditLog => Icon::AuditLog,
        SettingsSection::Bans => Icon::ServerBans,
        SettingsSection::Emoji => Icon::Smile,
        SettingsSection::Stickers => Icon::Sticker,
    }
}

pub(super) fn server_nav(ui: Ui<'_>, core: &ServerSettings) -> Vec<AnyElement> {
    nav_rows(ui.app, &core.server)
        .into_iter()
        .enumerate()
        .filter_map(|(index, row)| match row {
            NavRow::Heading(words) if index > 0 => Some(vec![nav_line(), nav_heading(ui, words)]),
            NavRow::Heading(words) => Some(vec![nav_heading(ui, words)]),
            NavRow::Line => Some(vec![nav_line()]),
            NavRow::Section(section) => {
                let press = ui.handle.act(move |screen, _, cx| {
                    screen.local.menu = None;
                    screen.commit_rename(cx);
                    screen.dispatch(Action::ServerSettingsSection(section), cx);
                });
                Some(vec![nav_page_with(
                    ui,
                    ("server-nav", index),
                    (section_label(section), core.section == section, false),
                    Some(icon(section)),
                    press,
                )])
            }
            NavRow::DeleteServer => {
                let press = ui.handle.send(|| Action::Ownership(OwnershipInput::Delete));
                Some(vec![nav_page_with(
                    ui,
                    ("server-nav", index),
                    (tr("common.delete_server"), false, true),
                    Some(Icon::Trash2),
                    press,
                )])
            }
        })
        .flatten()
        .collect()
}
