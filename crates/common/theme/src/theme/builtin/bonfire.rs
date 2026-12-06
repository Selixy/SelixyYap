use crate::theme::{Colour, Theme, rgb, rgba};

pub(crate) const BONFIRE: Theme = Theme {
    dark: true,
    rail: rgb(0x121214),
    sidebar: rgb(0x121214),
    panel: rgb(0x202024),
    chat: rgb(0x1a1a1e),
    stage: rgb(0x1a1a1e),
    raised: rgb(0x242429),
    field: rgb(0x202024),
    sunken: rgb(0x121214),
    hover: rgb(0x222225),
    active: rgb(0x2c2c30),
    row_hover: rgb(0x242428),
    line: rgb(0x38383f),
    outline: rgb(0x222225),
    outline_chat: rgb(0x29292d),
    outline_field: rgb(0x27282b),
    edge: rgb(0x303036),
    text: rgb(0xefeff1),
    secondary: rgb(0xabacb2),
    muted: rgb(0x96979e),
    faint: rgb(0x6c6f7c),
    accent: rgb(0x5865f2),
    accent_hover: rgb(0x4452bb),
    on_accent: rgb(0xffffff),
    accent_soft: rgba(0x5865f226),
    danger: rgb(0xd22d39),
    danger_hover: rgb(0xa9232e),
    on_danger: rgb(0xffffff),
    live: rgb(0x23a55a),
    loud: rgb(0xf0b232),
    link: rgb(0x4d96ee),
    button_default: rgba(0x97979f1f),
    button_default_hover: rgba(0x97979f29),
    overlay: rgb(0xffffff),
    shimmer: rgba(0xffffff10),
    reply_spine: rgb(0x474851),
    tooltip: rgb(0x242429),
    avatar: rgb(0x5c5e66),
    scrollbar_thin: rgb(0x5f606a),
    scrollbar_auto: rgb(0x666770),
    surface_highest: rgb(0x2c2d32),
    border_normal: rgba(0x97979f33),
};

impl Theme {
    pub fn bonfire(&self) -> bool {
        self.dark && self.link.rgb_part() == BONFIRE.link.rgb_part()
    }

    pub fn mention(&self) -> Colour {
        if self.bonfire() {
            rgb(0xc9cdfb)
        } else {
            self.link
        }
    }
}
