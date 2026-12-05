use gpui::{Div, InteractiveElement, ParentElement, Styled, black, div, px};

use super::trailing::GROUP;
use crate::{Glyph, Icon, Theme, color, metrics};

fn indicator(selected: bool, round: bool, theme: &Theme) -> Div {
    let ring = color(theme.muted);
    let accent = color(theme.accent);
    let accent_hover = color(theme.accent_hover);
    let radius = if round {
        metrics::ICON_MEDIUM
    } else {
        metrics::RADIUS_XS
    };
    let base = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::ICON_MEDIUM))
        .rounded(px(radius))
        .border(px(metrics::BORDER));
    if selected {
        return base
            .bg(accent)
            .border_color(ring.opacity(metrics::MENU_CONTROL_RING_SELECTED_ALPHA))
            .group_hover(GROUP, move |style| style.bg(accent_hover));
    }
    base.bg(black().opacity(metrics::MENU_CONTROL_FILL_ALPHA))
        .border_color(ring.opacity(metrics::MENU_CONTROL_RING_ALPHA))
        .group_hover(GROUP, move |style| {
            style.border_color(ring.opacity(metrics::MENU_CONTROL_RING_HOVER_ALPHA))
        })
}

pub(super) fn checkbox(selected: bool, theme: &Theme) -> Div {
    let mark = Glyph::new(Icon::Check)
        .size(metrics::MENU_CHECK_SIZE)
        .color(color(theme.on_accent));
    indicator(selected, false, theme).children(selected.then_some(mark))
}

pub(super) fn radio(selected: bool, theme: &Theme) -> Div {
    let dot = div()
        .size(px(metrics::RADIO_DOT))
        .rounded_full()
        .bg(color(theme.on_accent));
    indicator(selected, true, theme).children(selected.then_some(dot))
}
