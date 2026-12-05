use selixyyap_i18n::i18n::{fill, tr};
use selixyyap_model::chat::{Muting, NotifyLevel};

pub fn level_name(level: NotifyLevel) -> &'static str {
    match level {
        NotifyLevel::All => tr("place_menus.all_messages"),
        NotifyLevel::Mentions => tr("common.only_mentions"),
        NotifyLevel::Nothing => tr("place_menus.nothing"),
    }
}

pub fn inherited_name(in_category: bool) -> &'static str {
    if in_category {
        tr("place_menus.use_category_default")
    } else {
        tr("place_menus.use_server_default")
    }
}

pub fn mute_label(muted: bool, category: bool) -> &'static str {
    match (muted, category) {
        (false, false) => tr("place_menus.mute_channel"),
        (false, true) => tr("place_menus.mute_category"),
        (true, false) => tr("place_menus.unmute_channel"),
        (true, true) => tr("place_menus.unmute_category"),
    }
}

pub fn muting_name(muting: Muting) -> String {
    match muting {
        Muting::Minutes(15) => tr("place_menus.for_15_minutes").into(),
        Muting::Minutes(60) => tr("place_menus.for_1_hour").into(),
        Muting::Minutes(minutes) if minutes % 60 == 0 => {
            fill(tr("place_menus.for_hours"), &[&(minutes / 60)])
        }
        Muting::Minutes(minutes) => fill(tr("place_menus.for_minutes"), &[&minutes]),
        Muting::Always | Muting::Off => tr("place_menus.until_i_turn_it_back_on").into(),
    }
}
