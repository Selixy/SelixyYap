use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::Icon;

mod groups;
mod page;
mod subs;

pub(crate) use groups::GROUPS;
pub(crate) use page::{page_pinned, page_sections, pinned_lift};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Profile,
    Account,
    DataPrivacy,
    Messaging,
    Notifications,
    Nitro,
    ServerBoost,
    Subscriptions,
    GiftInventory,
    Billing,
    VoiceVideo,
    Appearance,
    Accessibility,
    System,
    Language,
    ActivityPrivacy,
    ConnectedApps,
    Developer,
    Plugins,
}

impl Section {
    pub fn title(self) -> &'static str {
        match self {
            Self::Profile => tr("settings.edit_profiles"),
            Self::Account => tr("settings.account"),
            Self::DataPrivacy => tr("settings.data_privacy"),
            Self::Messaging => tr("settings.messaging_permissions"),
            Self::Notifications => tr("settings.notifications"),
            Self::Nitro => tr("settings.nitro"),
            Self::ServerBoost => tr("settings.server_boost"),
            Self::Subscriptions => tr("settings.subscriptions"),
            Self::GiftInventory => tr("settings.gift_inventory"),
            Self::Billing => tr("settings.billing"),
            Self::VoiceVideo => tr("settings.voice_video"),
            Self::Appearance => tr("common.appearance"),
            Self::Accessibility => tr("settings.accessibility"),
            Self::System => tr("settings.system"),
            Self::Language => tr("settings.language_time"),
            Self::ActivityPrivacy => tr("settings.activity_privacy"),
            Self::ConnectedApps => tr("settings.connected_apps"),
            Self::Developer => tr("common.developer"),
            Self::Plugins => tr("common.plugins"),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Profile => "section-profile",
            Self::Account => "section-account",
            Self::DataPrivacy => "section-data-privacy",
            Self::Messaging => "section-messaging",
            Self::Notifications => "section-notifications",
            Self::Nitro => "section-nitro",
            Self::ServerBoost => "section-server-boost",
            Self::Subscriptions => "section-subscriptions",
            Self::GiftInventory => "section-gift-inventory",
            Self::Billing => "section-billing",
            Self::VoiceVideo => "section-voice-video",
            Self::Appearance => "section-appearance",
            Self::Accessibility => "section-accessibility",
            Self::System => "section-system",
            Self::Language => "section-language",
            Self::ActivityPrivacy => "section-activity-privacy",
            Self::ConnectedApps => "section-connected-apps",
            Self::Developer => "section-developer",
            Self::Plugins => "section-plugins",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Profile => Icon::User,
            Self::Account => Icon::ServerProfile,
            Self::DataPrivacy => Icon::SettingsPrivacy,
            Self::Messaging => Icon::ChatShield,
            Self::Notifications => Icon::Bell,
            Self::Nitro => Icon::Nitro,
            Self::ServerBoost => Icon::Boost,
            Self::Subscriptions => Icon::SettingsSubscriptions,
            Self::GiftInventory => Icon::SettingsGift,
            Self::Billing => Icon::SettingsBilling,
            Self::VoiceVideo => Icon::Mic,
            Self::Appearance => Icon::Palette,
            Self::Accessibility => Icon::Accessibility,
            Self::System => Icon::Keyboard,
            Self::Language => Icon::Language,
            Self::ActivityPrivacy => Icon::UserGamepad,
            Self::ConnectedApps => Icon::SettingsConnected,
            Self::Developer => Icon::Code,
            Self::Plugins => Icon::Settings,
        }
    }
}
