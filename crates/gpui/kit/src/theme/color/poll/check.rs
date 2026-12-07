use gpui::{App, Hsla};

use super::answer::poll_answer_color;
use crate::theme;
use crate::theme::color::{color, rgb_color};

const VICTOR_CHECK: u32 = 0x008545;

pub fn poll_check_colors(closed: bool, victor: bool, cx: &App) -> (Hsla, Hsla) {
    let theme = theme(cx);
    match (closed, victor) {
        (true, true) => (rgb_color(VICTOR_CHECK), color(theme.on_accent)),
        (true, false) => (color(theme.text), poll_answer_color()),
        _ => (color(theme.accent), color(theme.on_accent)),
    }
}
