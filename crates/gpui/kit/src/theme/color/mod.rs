mod notice;
mod poll;
mod text;
mod wash;

use gpui::{Hsla, Rgba};
use selixyyap_theme::{
    backdrop::{self, CONTROL_HOVER_WASH},
    theme::Colour,
};

pub use notice::*;
pub use poll::*;
pub use text::*;
pub use wash::*;

const LOCKED_UPLOAD: u32 = 0x4f505a;
pub const SELECTION_ICON: u32 = 0x4d4f57;
pub const UPLOAD_BADGE_INK: u32 = 0x80848e;
pub const UPDATE_ICON: u32 = 0x23a55a;
pub const GIFT_GLOW_PINK: u32 = 0x4c074e;
pub const GIFT_GLOW_BLUE: u32 = 0x170972;
pub const GIFT_PILL_PINK: u32 = 0x9b1da5;
pub const GIFT_PILL_BLUE: u32 = 0x1e2353;
pub const GIFT_BANNER_WASH: u32 = 0x97979f;
pub const GIFT_STRONG_INK: u32 = 0xffffff;
pub const VIEWER_SCRIM_ALPHA: f32 = 0.92;
pub const BOOST_INK: u32 = 0xffffff;
pub const BOOST_PINK: u32 = 0xff73fa;
pub const CHECKOUT_GEM: u32 = 0xff4cd2;
pub const CHECKOUT_NITRO: u32 = 0xb546c2;
pub const BOOST_PAGE_INKS: [u32; 2] = [0x4b2a6b, 0x120b1c];
pub const BOOST_PAGE_CARD: u32 = 0x201a28;
pub const BOOST_PAGE_FILM: u32 = 0x1d1170;
pub const BOOST_PAGE_RAIL: u32 = 0x474464;
pub const BOOST_TIER_RINGS: [u32; 3] = [0x202024, 0x211e40, 0x201d3d];
pub const BOOST_PAGE_MUTED: u32 = 0x94959c;
pub const BOOST_PAGE_SECONDARY: u32 = 0xaaaab1;
pub const BOOST_PAGE_RECOMMENDED: u32 = 0xff4cd2;
pub const BOOST_FAQ_INK: u32 = 0xeeedf1;
pub const BOOST_FAQ_CLOSED: [u32; 2] = [0x171020, 0x261f2e];
pub const BOOST_FAQ_OPEN: [u32; 2] = [0x1d1627, 0x4f4b58];
pub const BOOST_BANNER_INKS: [u32; 2] = [0x3442d9, 0x9b44f7];

pub fn color(colour: Colour) -> Hsla {
    let channel = |value: u8| f32::from(value) / 255.0;
    Rgba {
        r: channel(colour.red()),
        g: channel(colour.green()),
        b: channel(colour.blue()),
        a: channel(colour.alpha()),
    }
    .into()
}

pub fn rgb_color(rgb: u32) -> Hsla {
    color(Colour::rgb(rgb))
}

pub fn locked_upload_color() -> Hsla {
    rgb_color(LOCKED_UPLOAD)
}

pub fn card_block_color() -> Hsla {
    wash_color(CONTROL_HOVER_WASH)
}

pub fn wash_color(alpha: f32) -> Hsla {
    color(
        backdrop::Rgba {
            a: alpha,
            ..backdrop::WASH
        }
        .into(),
    )
}
