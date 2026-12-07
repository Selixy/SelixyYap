use super::Section;

pub(crate) const GROUPS: [(Option<&str>, &[Section]); 6] = [
    (
        None,
        &[
            Section::Account,
            Section::DataPrivacy,
            Section::Messaging,
            Section::Notifications,
        ],
    ),
    (
        Some("settings.billing"),
        &[
            Section::Nitro,
            Section::ServerBoost,
            Section::Subscriptions,
            Section::GiftInventory,
            Section::Billing,
        ],
    ),
    (
        Some("settings.experience"),
        &[
            Section::VoiceVideo,
            Section::Appearance,
            Section::Accessibility,
            Section::System,
            Section::Language,
        ],
    ),
    (
        Some("settings.games_apps"),
        &[Section::ActivityPrivacy, Section::ConnectedApps],
    ),
    (Some("settings.other"), &[Section::Plugins]),
    (None, &[Section::Developer]),
];
