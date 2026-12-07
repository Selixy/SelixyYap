use selixyyap_core::{chat::SettingsSection, i18n::tr};

pub fn section_label(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Profile => tr("common.server_profile"),
        SettingsSection::Engagement => tr("common.engagement"),
        SettingsSection::BoostPerks => tr("common.boost_perks"),
        SettingsSection::Members => tr("common.members_2"),
        SettingsSection::Roles => tr("common.roles_2"),
        SettingsSection::Invites => tr("common.invites"),
        SettingsSection::Safety => tr("common.safety_setup"),
        SettingsSection::AuditLog => tr("common.audit_log"),
        SettingsSection::Bans => tr("server_settings.bans"),
        SettingsSection::Emoji => tr("common.emoji"),
        SettingsSection::Stickers => tr("common.stickers"),
        SettingsSection::Template => tr("server_settings.template.title"),
    }
}

pub(super) fn group(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Emoji | SettingsSection::Stickers => tr("server_settings.expression"),
        SettingsSection::Members | SettingsSection::Roles | SettingsSection::Invites => {
            tr("server_settings.people")
        }
        SettingsSection::Safety | SettingsSection::AuditLog | SettingsSection::Bans => {
            tr("server_settings.moderation")
        }
        _ => "",
    }
}
