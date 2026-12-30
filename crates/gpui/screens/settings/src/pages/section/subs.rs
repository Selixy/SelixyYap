use selixyyap_core::i18n::tr;

use super::Section;

pub struct Sub {
    pub id: &'static str,
    pub title: &'static str,
}

impl Section {
    pub fn subs(self) -> Vec<Sub> {
        let parts: &[(&str, &str)] = match self {
            Self::Profile | Self::Nitro | Self::ServerBoost | Self::Subscriptions => &[],
            Self::Account => &[
                ("sub-account-info", "settings.account.account_info"),
                (
                    "sub-account-security",
                    "settings.account.password_and_security",
                ),
                ("sub-account-standing", "settings.account.account_standing"),
                ("sub-account-family", "settings.account.family_center"),
            ],
            Self::DataPrivacy => &[
                (
                    "sub-data-usage",
                    "settings.data_privacy.how_discord_uses_data",
                ),
                (
                    "sub-profile-privacy",
                    "settings.data_privacy.profile_privacy",
                ),
            ],
            Self::Messaging => &[
                ("sub-content", "settings.messaging.content_filters"),
                ("sub-spam", "settings.messaging.spam_filters"),
                ("sub-direct", "common.direct_messages_2"),
                ("sub-friend-requests", "settings.messaging.friend_requests"),
                ("sub-games", "settings.messaging.connected_games"),
                ("sub-blocked", "settings.blocked.ignore_block"),
            ],
            Self::Notifications => &[
                ("sub-notifications-overview", "common.overview"),
                ("sub-notifications-sounds", "common.sounds"),
                ("sub-notifications-badges", "settings.notifications.badges"),
                ("sub-notifications-email", "settings.notifications.email"),
                (
                    "sub-notifications-advanced",
                    "settings.notifications.advanced",
                ),
            ],
            Self::GiftInventory => &[
                ("sub-gift-codes", "settings.gift_inventory.redeem_codes"),
                ("sub-gift-badge", "settings.gift_inventory.gifter_badge"),
                (
                    "sub-gift-purchased",
                    "settings.gift_inventory.purchased_gifts",
                ),
            ],
            Self::Billing => &[
                ("sub-payment-methods", "settings.billing.payment_methods"),
                ("sub-transactions", "settings.billing.transaction_history"),
            ],
            Self::VoiceVideo => &[
                ("sub-voice", "common.voice"),
                ("sub-camera", "settings.camera.camera"),
                ("sub-streaming", "settings.streaming.streaming"),
                ("sub-voice-sounds", "common.sounds"),
                ("sub-soundboard", "common.soundboard"),
                ("sub-voice-advanced", "settings.voice_video.advanced"),
            ],
            Self::Appearance => &[
                ("sub-theme", "settings.appearance.theme"),
                ("sub-messages", "common.messages"),
                ("sub-chat-box", "settings.appearance.chat_box"),
            ],
            Self::Accessibility => &[
                ("sub-text-readability", "settings.messages.text_readability"),
                ("sub-visual-density", "settings.messages.visual_density"),
                (
                    "sub-colour-contrast",
                    "settings.messages.color_and_contrast",
                ),
                ("sub-reduced-motion", "settings.messages.reduced_motion"),
                (
                    "sub-audio-reader",
                    "settings.messages.audio_and_screen_reader",
                ),
            ],
            Self::System => &[
                ("sub-keybinds", "settings.keybinds.custom_keybinds"),
                (
                    "sub-default-keybinds",
                    "settings.default_keybinds.default_keybinds",
                ),
                ("sub-updates", "settings.updates.updates"),
            ],
            Self::Language | Self::Developer | Self::Plugins => &[],
            Self::ActivityPrivacy => &[
                ("sub-share", "settings.activity.what_activity_i_share"),
                (
                    "sub-share-where",
                    "settings.activity.where_i_share_activity",
                ),
                ("sub-share-join", "settings.activity.activity_joining"),
            ],
            Self::ConnectedApps => &[
                ("sub-connections", "common.connections"),
                ("sub-authorised-apps", "settings.messaging.authorised_apps"),
            ],
        };
        parts
            .iter()
            .map(|&(id, title)| Sub {
                id,
                title: tr(title),
            })
            .collect()
    }
}
