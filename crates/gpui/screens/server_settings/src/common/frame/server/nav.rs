use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_core::{
    application::{Action, OwnershipInput, ServerSettings},
    i18n::tr,
    links::APP_DIRECTORY,
};
use selixyyap_server_settings::{NavRow, nav_rows, section_label};

use selixyyap_core::chat::SettingsSection;
use selixyyap_gpui_kit::{Icon, NavItem, metrics};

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
        SettingsSection::Template => Icon::ServerTemplate,
    }
}

fn app_directory(index: usize) -> AnyElement {
    let item = NavItem::new(
        ("server-nav", index),
        tr("server_settings.nav.app_directory"),
    )
    .icon(Icon::Apps)
    .external()
    .on_click(|_, _, cx| cx.open_url(APP_DIRECTORY));
    div()
        .pb(px(metrics::LAYER_NAV_GAP))
        .child(item)
        .into_any_element()
}

pub(super) fn server_nav(ui: Ui<'_>, core: &ServerSettings) -> Vec<AnyElement> {
    nav_rows(ui.app, &core.server)
        .into_iter()
        .enumerate()
        .flat_map(|(index, row)| match row {
            NavRow::Heading(words) if index > 0 => vec![nav_line(), nav_heading(ui, words)],
            NavRow::Heading(words) => vec![nav_heading(ui, words)],
            NavRow::Line => vec![nav_line()],
            NavRow::Section(section) => {
                let press = ui.handle.act(move |screen, _, cx| {
                    screen.local.menu = None;
                    screen.commit_rename(cx);
                    screen.dispatch(Action::ServerSettingsSection(section), cx);
                });
                vec![nav_page_with(
                    ui,
                    ("server-nav", index),
                    (section_label(section), core.section == section, false),
                    Some(icon(section)),
                    press,
                )]
            }
            NavRow::AppDirectory => vec![app_directory(index)],
            NavRow::DeleteServer => {
                let press = ui.handle.send(|| Action::Ownership(OwnershipInput::Delete));
                vec![nav_page_with(
                    ui,
                    ("server-nav", index),
                    (tr("common.delete_server"), false, true),
                    Some(Icon::Trash2),
                    press,
                )]
            }
        })
        .collect()
}
