use selixyyap_core::{
    application::{BOOSTED, SETUP_TIPS, WELCOME, WELCOME_STICKER},
    i18n::later,
};

pub(super) const TIMEOUTS: [&str; 5] = [
    later("server_settings.profile.1_minute"),
    later("server_settings.profile.5_minutes"),
    later("server_settings.profile.15_minutes"),
    later("server_settings.profile.30_minutes"),
    later("common.1_hour"),
];

pub(super) const SYSTEM_MESSAGES: [(u64, &str); 4] = [
    (
        WELCOME,
        later("server_settings.profile.send_a_random_welcome_message_when_someo"),
    ),
    (
        WELCOME_STICKER,
        later("server_settings.profile.prompt_members_to_reply_to_welcome_messa"),
    ),
    (
        BOOSTED,
        later("server_settings.profile.send_a_message_when_someone_boosts_this"),
    ),
    (
        SETUP_TIPS,
        later("server_settings.profile.send_helpful_tips_for_server_setup"),
    ),
];
