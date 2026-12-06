#[cfg(feature = "discord")]
use selixyyap_discord::client_theme::Standard;

use crate::theme::{BONFIRE, BuiltIn, Colour, Theme};
use selixyyap_i18n::i18n::later;

const ASH: Theme = Theme {
    dark: true,
    rail: Colour::rgb(0x2c2d32),
    sidebar: Colour::rgb(0x2c2d32),
    panel: Colour::rgb(0x36373e),
    chat: Colour::rgb(0x323339),
    stage: Colour::rgb(0x323339),
    raised: Colour::rgb(0x393a41),
    field: Colour::rgb(0x36373e),
    sunken: Colour::rgb(0x2c2d32),
    hover: Colour::rgb(0x393a3f),
    active: Colour::rgb(0x414248),
    row_hover: Colour::rgb(0x3a3b41),
    line: Colour::rgb(0x4b4c52),
    outline: Colour::rgb(0x393a3f),
    outline_chat: Colour::rgb(0x3e3f45),
    outline_field: Colour::rgb(0x3d3e43),
    edge: Colour::rgb(0x45454b),
    text: Colour::rgb(0xf3f3f4),
    secondary: Colour::rgb(0xc5c6ca),
    muted: Colour::rgb(0xabacb2),
    faint: Colour::rgb(0x6d6f78),
    accent: Colour::rgb(0x5865f2),
    accent_hover: Colour::rgb(0x4452bb),
    on_accent: Colour::rgb(0xffffff),
    accent_soft: Colour::rgba(0x5865f226),
    danger: Colour::rgb(0xd22d39),
    danger_hover: Colour::rgb(0xa9232e),
    on_danger: Colour::rgb(0xffffff),
    live: Colour::rgb(0x23a55a),
    loud: Colour::rgb(0xf0b232),
    link: Colour::rgb(0x76aff6),
    button_default: Colour::rgba(0x97979f1f),
    button_default_hover: Colour::rgba(0x97979f29),
    overlay: Colour::rgb(0xffffff),
    shimmer: Colour::rgba(0xffffff10),
    reply_spine: Colour::rgb(0x595a63),
    tooltip: Colour::rgb(0x393a41),
    avatar: Colour::rgb(0x68686f),
    scrollbar_thin: Colour::rgb(0x767780),
    scrollbar_auto: Colour::rgb(0x7d7e87),
    surface_highest: Colour::rgb(0x3f4048),
    border_normal: Colour::rgba(0x97979f33),
};

const ONYX: Theme = Theme {
    dark: true,
    rail: Colour::rgb(0x000000),
    sidebar: Colour::rgb(0x000000),
    panel: Colour::rgb(0x000000),
    chat: Colour::rgb(0x000000),
    stage: Colour::rgb(0x000000),
    raised: Colour::rgb(0x0a0a0c),
    field: Colour::rgb(0x000000),
    sunken: Colour::rgb(0x000000),
    hover: Colour::rgb(0x121213),
    active: Colour::rgb(0x1e1e20),
    row_hover: Colour::rgb(0x141415),
    line: Colour::rgb(0x2c2c2e),
    outline: Colour::rgb(0x121213),
    outline_chat: Colour::rgb(0x1a1a1b),
    outline_field: Colour::rgb(0x181819),
    edge: Colour::rgb(0x232325),
    text: Colour::rgb(0xd4d5d8),
    secondary: Colour::rgb(0x96979e),
    muted: Colour::rgb(0x81828a),
    faint: Colour::rgb(0x6c6f7c),
    accent: Colour::rgb(0x5865f2),
    accent_hover: Colour::rgb(0x4452bb),
    on_accent: Colour::rgb(0xffffff),
    accent_soft: Colour::rgba(0x5865f226),
    danger: Colour::rgb(0xd22d39),
    danger_hover: Colour::rgb(0xa9232e),
    on_danger: Colour::rgb(0xffffff),
    live: Colour::rgb(0x23a55a),
    loud: Colour::rgb(0xf0b232),
    link: Colour::rgb(0x2781e7),
    button_default: Colour::rgba(0x97979f1f),
    button_default_hover: Colour::rgba(0x97979f33),
    overlay: Colour::rgb(0xffffff),
    shimmer: Colour::rgba(0xffffff10),
    reply_spine: Colour::rgb(0x383940),
    tooltip: Colour::rgb(0x0a0a0c),
    avatar: Colour::rgb(0x555559),
    scrollbar_thin: Colour::rgb(0x595a63),
    scrollbar_auto: Colour::rgb(0x595a63),
    surface_highest: Colour::rgb(0x17181b),
    border_normal: Colour::rgba(0x97979f3d),
};

const LIGHT: Theme = Theme {
    dark: false,
    rail: Colour::rgb(0xf3f3f4),
    sidebar: Colour::rgb(0xf3f3f4),
    panel: Colour::rgb(0xfbfbfb),
    chat: Colour::rgb(0xfbfbfb),
    stage: Colour::rgb(0xfbfbfb),
    raised: Colour::rgb(0xffffff),
    field: Colour::rgb(0xfbfbfb),
    sunken: Colour::rgb(0xf3f3f4),
    hover: Colour::rgb(0xe8e8ea),
    active: Colour::rgb(0xe1e1e3),
    row_hover: Colour::rgb(0xe7e7e9),
    line: Colour::rgb(0xd8d8db),
    outline: Colour::rgb(0xe8e8ea),
    outline_chat: Colour::rgb(0xe3e3e6),
    outline_field: Colour::rgb(0xe4e4e6),
    edge: Colour::rgb(0xdedee0),
    text: Colour::rgb(0x2e2e34),
    secondary: Colour::rgb(0x595a63),
    muted: Colour::rgb(0x6c6d76),
    faint: Colour::rgb(0x80848e),
    accent: Colour::rgb(0x5865f2),
    accent_hover: Colour::rgb(0x4452bb),
    on_accent: Colour::rgb(0xffffff),
    accent_soft: Colour::rgba(0x5865f226),
    danger: Colour::rgb(0xd22d39),
    danger_hover: Colour::rgb(0xa9232e),
    on_danger: Colour::rgb(0xffffff),
    live: Colour::rgb(0x24934e),
    loud: Colour::rgb(0xaf7615),
    link: Colour::rgb(0x006dd4),
    button_default: Colour::rgb(0xdddde0),
    button_default_hover: Colour::rgb(0xdadadd),
    overlay: Colour::rgb(0x2e2e34),
    shimmer: Colour::rgba(0xffffffa0),
    reply_spine: Colour::rgb(0xc5c6ca),
    tooltip: Colour::rgb(0xffffff),
    avatar: Colour::rgb(0xbfbfc4),
    scrollbar_thin: Colour::rgb(0x8b8c94),
    scrollbar_auto: Colour::rgb(0x8f9097),
    surface_highest: Colour::rgb(0xffffff),
    border_normal: Colour::rgba(0x97979f66),
};

pub const STANDARD: [BuiltIn; 4] = [
    BuiltIn {
        id: "discord-ash",
        name: later("standard_theme.ash"),
        theme: ASH,
    },
    BuiltIn {
        id: "discord-dark",
        name: later("common.dark"),
        theme: BONFIRE,
    },
    BuiltIn {
        id: "discord-onyx",
        name: later("standard_theme.onyx"),
        theme: ONYX,
    },
    BuiltIn {
        id: "discord-light",
        name: later("common.light"),
        theme: LIGHT,
    },
];

#[cfg(feature = "discord")]
pub const fn id(standard: Standard) -> &'static str {
    match standard {
        Standard::Ash => STANDARD[0].id,
        Standard::Dark => STANDARD[1].id,
        Standard::Onyx => STANDARD[2].id,
        Standard::Light => STANDARD[3].id,
    }
}

#[cfg(feature = "discord")]
pub fn standard(id: &str) -> Option<Standard> {
    [
        Standard::Ash,
        Standard::Dark,
        Standard::Onyx,
        Standard::Light,
    ]
    .into_iter()
    .find(|standard| self::id(*standard) == id)
}

#[cfg(all(test, feature = "discord"))]
mod tests {
    use super::*;

    #[test]
    fn every_standard_theme_has_its_id_and_is_found_by_it() {
        for built_in in &STANDARD {
            let standard = standard(built_in.id).expect("a standard theme");
            assert_eq!(id(standard), built_in.id);
        }
        assert_eq!(standard("bonfire"), None);
    }
}
