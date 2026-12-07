use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::{BOOST_PINK, Glyph, Icon, metrics, rgb_color};

use crate::common::Ui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Knob {
    Start,
    Reached,
    Locked,
}

pub(super) fn rail(ui: Ui<'_>, knob: Knob, lit: bool, last: bool) -> AnyElement {
    let pink = rgb_color(BOOST_PINK);
    let grey = ui.ink(|theme| theme.line);
    let size = match knob {
        Knob::Start => metrics::STICKER_START_DOT,
        Knob::Reached | Knob::Locked => metrics::STICKER_CURRENT_DOT,
    };
    let mark = (knob == Knob::Reached).then(|| {
        Glyph::new(Icon::Check)
            .size(metrics::ICON_SMALL)
            .color(ui.ink(|theme| theme.on_accent))
    });
    let dot = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded_full()
        .bg(if knob == Knob::Locked {
            ui.ink(|theme| theme.muted)
        } else {
            pink
        })
        .children(mark);
    let line = div()
        .flex_1()
        .w(px(metrics::STICKER_RAIL_LINE))
        .bg(if lit { pink } else { grey });
    div()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .w(px(metrics::STICKER_RAIL_WIDTH))
        .child(dot)
        .children((!last).then_some(line))
        .into_any_element()
}
