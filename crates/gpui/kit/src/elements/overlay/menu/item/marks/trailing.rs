use gpui::{AnyElement, App, Hsla, IntoElement};

use super::{
    super::MenuItem,
    control::{checkbox, radio},
};
use crate::{Glyph, Icon, theme};

pub(in super::super) const GROUP: &str = "menu-item";

pub(in super::super) struct Tone {
    pub muted: Hsla,
    pub lit: Hsla,
    pub check: Hsla,
    pub check_lit: Hsla,
}

pub(in super::super) fn trailing(
    item: &MenuItem,
    tone: &Tone,
    size: f32,
    cx: &App,
) -> Vec<AnyElement> {
    let glyph = |icon, rest, lit| {
        Glyph::new(icon)
            .size(size)
            .color(rest)
            .group_hover(GROUP, lit)
            .into_any_element()
    };
    let current = item
        .current
        .then(|| glyph(Icon::Check, tone.check, tone.check_lit));
    let checked = item
        .checked
        .map(|selected| checkbox(selected, &theme(cx)).into_any_element());
    let caret = item
        .submenu
        .then(|| glyph(Icon::ChevronRight, tone.muted, tone.lit));
    let radio = item
        .radio
        .map(|selected| radio(selected, &theme(cx)).into_any_element());
    current
        .into_iter()
        .chain(checked)
        .chain(caret)
        .chain(radio)
        .collect()
}
