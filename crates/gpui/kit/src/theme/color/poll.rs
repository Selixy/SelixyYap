use gpui::{App, Hsla};
use selixyyap_theme::backdrop::{ACTIVE_WASH, CONTROL_HOVER_WASH, MUTED_WASH};

use super::{text::tinted, wash_color};

const NORMAL_FILL_DARK: u32 = 0x52495e;
const VOTED_FILL_DARK: u32 = 0x362f85;
const VICTOR_FILL_DARK: u32 = 0x2c4e42;
const VOTED_OUTLINE_DARK: u32 = 0xa2b0fd;
const VICTOR_OUTLINE_DARK: u32 = 0x3d9e60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollInk {
    Normal,
    Voted,
    Victor,
}

pub fn poll_answer_color() -> Hsla {
    wash_color(MUTED_WASH)
}

pub fn poll_fill_color(ink: PollInk, cx: &App) -> Hsla {
    match ink {
        PollInk::Normal => {
            tinted(cx, NORMAL_FILL_DARK, |theme| theme.hover).opacity(CONTROL_HOVER_WASH)
        }
        PollInk::Voted => {
            tinted(cx, VOTED_FILL_DARK, |theme| theme.accent).opacity(ACTIVE_WASH)
        }
        PollInk::Victor => {
            tinted(cx, VICTOR_FILL_DARK, |theme| theme.live).opacity(ACTIVE_WASH)
        }
    }
}

pub fn poll_outline_color(ink: PollInk, cx: &App) -> Option<Hsla> {
    match ink {
        PollInk::Normal => None,
        PollInk::Voted => Some(tinted(cx, VOTED_OUTLINE_DARK, |theme| theme.accent)),
        PollInk::Victor => Some(tinted(cx, VICTOR_OUTLINE_DARK, |theme| theme.live)),
    }
}
