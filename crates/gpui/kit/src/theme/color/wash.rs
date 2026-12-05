use gpui::{App, Hsla};
use selixyyap_look::{DotInk, dot_color};

use super::{color, rgb_color};
use crate::theme;

const SELECTION_DARK: u32 = 0x0535a4;
const SELECTION_LIGHT: u32 = 0xb4d5ff;
const DANGER_WASH_DARK: u32 = 0x620615;
const DANGER_WASH_LIGHT: f32 = 0.08;

pub fn speaker_color(cx: &App) -> Hsla {
    let theme = theme(cx);
    dot_color(DotInk::Live, theme.dark).map_or_else(|| color(theme.live), rgb_color)
}

pub fn selection_color(cx: &App) -> Hsla {
    rgb_color(if theme(cx).dark {
        SELECTION_DARK
    } else {
        SELECTION_LIGHT
    })
}

pub fn danger_wash_color(cx: &App) -> Hsla {
    let theme = theme(cx);
    if theme.dark {
        rgb_color(DANGER_WASH_DARK)
    } else {
        color(theme.danger).opacity(DANGER_WASH_LIGHT)
    }
}
