use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::Icon;

mod groups;
mod page;
mod subs;

pub(crate) use groups::GROUPS;
pub(crate) use page::{has_page, page_sections};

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
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Profile | Self::Account => Icon::User,
            Self::DataPrivacy => Icon::Shield,
            Self::Messaging => Icon::MessageCircle,
            Self::Notifications => Icon::Bell,
            Self::Nitro => Icon::Nitro,
            Self::ServerBoost => Icon::Boost,
            Self::Subscriptions => Icon::Crown,
            Self::GiftInventory => Icon::Gem,
            Self::Billing => Icon::Store,
            Self::VoiceVideo => Icon::Mic,
            Self::Appearance => Icon::Palette,
            Self::Accessibility => Icon::Eye,
            Self::System => Icon::Settings,
            Self::Language => Icon::Clock,
            Self::ActivityPrivacy => Icon::Gamepad,
            Self::ConnectedApps => Icon::Link,
            Self::Developer => Icon::Hash,
        }
    }
}
