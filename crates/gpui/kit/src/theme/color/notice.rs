use gpui::{App, Hsla};

use super::rgb_color;
use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    Positive,
    Info,
    Warning,
    Danger,
}

struct Inks {
    dark: [u32; 2],
    light: [u32; 2],
}

fn inks(tone: NoticeTone) -> Inks {
    match tone {
        NoticeTone::Positive => Inks {
            dark: [0x002b0e, 0x99e0ad],
            light: [0xc8ffd8, 0x00461f],
        },
        NoticeTone::Info => Inks {
            dark: [0x00234f, 0xb0d2ff],
            light: [0xe5efff, 0x003873],
        },
        NoticeTone::Warning => Inks {
            dark: [0x431000, 0xffc356],
            light: [0xffe7cf, 0x5e2700],
        },
        NoticeTone::Danger => Inks {
            dark: [0x4f000f, 0xffc0bd],
            light: [0xffdedd, 0x690917],
        },
    }
}

pub fn notice_colors(tone: NoticeTone, cx: &App) -> (Hsla, Hsla) {
    let inks = inks(tone);
    let [ground, text] = if theme(cx).dark {
        inks.dark
    } else {
        inks.light
    };
    (rgb_color(ground), rgb_color(text))
}

const WARNING_BUTTON_DARK: u32 = 0x000000;
const BANNER_INFO_GROUND: u32 = 0x20377e;
const BANNER_INFO_EDGE: u32 = 0x0b6dd8;
const BANNER_INFO_GROUND_ALPHA: f32 = 0.0784;
const BANNER_INFO_EDGE_ALPHA: f32 = 0.5216;
const BADGE_NEUTRAL: u32 = 0x97979f;
const BADGE_NEUTRAL_ALPHA: f32 = 0.12;
const BADGE_POSITIVE: u32 = 0x1c4235;
const BADGE_POSITIVE_ALPHA: f32 = 0.0784;

pub fn notice_button_color(tone: NoticeTone, cx: &App) -> Hsla {
    match tone {
        NoticeTone::Warning if theme(cx).dark => rgb_color(WARNING_BUTTON_DARK),
        _ => notice_colors(tone, cx).1,
    }
}

pub fn info_banner_colors() -> (Hsla, Hsla) {
    (
        rgb_color(BANNER_INFO_GROUND).opacity(BANNER_INFO_GROUND_ALPHA),
        rgb_color(BANNER_INFO_EDGE).opacity(BANNER_INFO_EDGE_ALPHA),
    )
}

pub fn badge_ground_color(positive: bool) -> Hsla {
    if positive {
        rgb_color(BADGE_POSITIVE).opacity(BADGE_POSITIVE_ALPHA)
    } else {
        rgb_color(BADGE_NEUTRAL).opacity(BADGE_NEUTRAL_ALPHA)
    }
}
