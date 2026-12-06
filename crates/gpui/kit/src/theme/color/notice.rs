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

pub fn notice_button_color(tone: NoticeTone, cx: &App) -> Hsla {
    match tone {
        NoticeTone::Warning if theme(cx).dark => rgb_color(WARNING_BUTTON_DARK),
        _ => notice_colors(tone, cx).1,
    }
}
