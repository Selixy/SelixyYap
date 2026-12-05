use selixyyap_core::i18n::later;

pub type Level = (u8, &'static str, &'static str, Option<u32>);

pub const GREEN: u32 = 0x23a55a;

pub const YELLOW: u32 = 0xf0b232;

pub const ORANGE: u32 = 0xf57731;

pub const RED: u32 = 0xf23f43;

pub const NOT_FOR_COMMUNITY: &str =
    later("server_settings.moderation.this_option_is_not_available_for_communi");

pub const LEVELS: [Level; 5] = [
    (
        0,
        later("server_settings.moderation.none"),
        later("server_settings.moderation.unrestricted"),
        None,
    ),
    (
        1,
        later("server_settings.moderation.low"),
        later("server_settings.moderation.must_have_a_verified_email_on_their_disc"),
        Some(GREEN),
    ),
    (
        2,
        later("common.medium"),
        later("server_settings.moderation.must_also_be_registered_on_discord_for_l"),
        Some(YELLOW),
    ),
    (
        3,
        later("server_settings.moderation.high"),
        later("server_settings.moderation.must_also_be_a_member_of_this_server_for"),
        Some(ORANGE),
    ),
    (
        4,
        later("server_settings.moderation.highest"),
        later("server_settings.moderation.must_have_a_verified_phone_on_their_disc"),
        Some(RED),
    ),
];

pub const FILTERS: [Level; 3] = [
    (
        2,
        later("server_settings.moderation.filter_messages_from_all_members"),
        later("server_settings.moderation.all_messages_will_be_filtered_for_sensit"),
        Some(RED),
    ),
    (
        1,
        later("server_settings.moderation.filter_messages_from_server_members_with"),
        later("server_settings.moderation.messages_from_server_members_without_a_r"),
        Some(YELLOW),
    ),
    (
        0,
        later("server_settings.moderation.do_not_filter"),
        later("server_settings.moderation.messages_will_not_be_filtered_for_sensit"),
        None,
    ),
];

pub const MODERATORS: &str =
    later("server_settings.moderation.moderators_must_have_two_factor_authenti");
