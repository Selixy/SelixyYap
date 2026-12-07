use selixyyap_gpui_kit::{BOOST_TIER_RINGS, Icon};

#[derive(Clone, Copy)]
pub(crate) enum Rail {
    Start,
    Middle,
    End,
}

pub(crate) struct Tier {
    pub rail: Rail,
    pub ring: u32,
    pub art: &'static str,
    pub name: &'static str,
    pub boosts: u32,
    pub perks: [(Icon, &'static str); 4],
}

pub(crate) const TIERS: [Tier; 3] = [
    Tier {
        rail: Rail::Start,
        ring: BOOST_TIER_RINGS[0],
        art: "boost-tier-1",
        name: "server_settings.boost.learn_level_1",
        boosts: 2,
        perks: [
            (Icon::Smile, "server_settings.boost.learn_emoji_slots"),
            (Icon::Soundboard, "server_settings.boost.learn_soundboard_slots"),
            (Icon::Gif, "server_settings.boost.learn_animated_icon"),
            (Icon::Headphones, "server_settings.boost.learn_better_audio"),
        ],
    },
    Tier {
        rail: Rail::Middle,
        ring: BOOST_TIER_RINGS[1],
        art: "boost-tier-2",
        name: "server_settings.boost.learn_level_2",
        boosts: 7,
        perks: [
            (Icon::ScreenShare, "server_settings.boost.learn_hd_streaming"),
            (Icon::FileUpload, "server_settings.boost.learn_uploads_50"),
            (Icon::RoleShield, "server_settings.boost.learn_role_icons"),
            (Icon::Image, "server_settings.boost.learn_banner"),
        ],
    },
    Tier {
        rail: Rail::End,
        ring: BOOST_TIER_RINGS[2],
        art: "boost-tier-3",
        name: "server_settings.boost.learn_level_3",
        boosts: 14,
        perks: [
            (Icon::StarFilled, "server_settings.boost.learn_invite_link"),
            (Icon::FileUpload, "server_settings.boost.learn_uploads_100"),
            (Icon::Headphones, "server_settings.boost.learn_best_audio"),
            (Icon::Gif, "server_settings.boost.learn_animated_banner"),
        ],
    },
];
