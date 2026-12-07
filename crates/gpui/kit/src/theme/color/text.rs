use gpui::{App, Hsla};

use super::{color, rgb_color};
use crate::theme;

const DANGER_TEXT_DARK: u32 = 0xf89797;
const POSITIVE_TEXT_DARK: u32 = 0x83c096;
const BRAND_TEXT_DARK: u32 = 0x949cf7;
const LINK_TEXT_DARK: u32 = 0x75a9f2;

pub(super) fn tinted(cx: &App, dark: u32, light: fn(&crate::Theme) -> crate::Colour) -> Hsla {
    let theme = theme(cx);
    if theme.dark {
        rgb_color(dark)
    } else {
        color(light(&theme))
    }
}

pub fn danger_text_color(cx: &App) -> Hsla {
    tinted(cx, DANGER_TEXT_DARK, |theme| theme.danger)
}

pub fn positive_text_color(cx: &App) -> Hsla {
    tinted(cx, POSITIVE_TEXT_DARK, |theme| theme.live)
}

pub fn brand_text_color(cx: &App) -> Hsla {
    tinted(cx, BRAND_TEXT_DARK, |theme| theme.accent)
}

pub fn link_text_color(cx: &App) -> Hsla {
    tinted(cx, LINK_TEXT_DARK, |theme| theme.link)
}
