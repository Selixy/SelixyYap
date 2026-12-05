use selixyyap_core::{
    i18n::tr,
    selixyyap_discord::privacy::{EVERYONE, NO_RELATION, SpamFilter},
};

pub const FILTERS: [SpamFilter; 3] = [
    SpamFilter::Everyone,
    SpamFilter::NonFriends,
    SpamFilter::Off,
];

pub fn filter_title(filter: SpamFilter) -> &'static str {
    match filter {
        SpamFilter::Everyone => tr("settings.messaging.filter_all_spam"),
        SpamFilter::NonFriends => tr("settings.messaging.filter_messages_from_non_friends_recomme"),
        SpamFilter::Off => tr("settings.messaging.don_t_filter_spam"),
    }
}

pub fn with_source(flags: u32, bit: u32, on: bool) -> u32 {
    if on { flags | bit } else { flags & !bit }
}

pub fn everyone(on: bool) -> u32 {
    if on {
        EVERYONE
    } else {
        EVERYONE & !NO_RELATION
    }
}
