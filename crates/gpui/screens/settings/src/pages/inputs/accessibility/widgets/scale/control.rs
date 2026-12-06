use gpui::{AnyElement, IntoElement, ParentElement, Styled, DefiniteLength, div, px, relative};
use selixyyap_gpui_kit::metrics;

use super::{Mark, label::label};
use crate::common::Ui;

const CONTENT: f32 = metrics::SETTINGS_CONTENT_WIDTH;
const TRACK: f32 = CONTENT - 2.0 * metrics::SCALE_INSET;

pub(super) fn offset(share: f32) -> f32 {
    metrics::SCALE_INSET + share.clamp(0.0, 1.0) * TRACK
}

pub(super) fn fraction(x: f32) -> DefiniteLength {
    relative(x / CONTENT)
}

pub(crate) fn scale(ui: Ui<'_>, marks: Vec<Mark>, share: f32) -> AnyElement {
    let track = ui.ink(|theme| theme.button_default);
    let accent = ui.ink(|theme| theme.accent);
    let knob = ui.ink(|theme| theme.on_accent);
    let muted = ui.ink(|theme| theme.muted);
    let at = offset(share);
    let ticks = marks
        .iter()
        .filter(|mark| mark.tick)
        .map(|mark| {
            div()
                .absolute()
                .top(px(metrics::SCALE_TICK_TOP))
                .left(fraction(offset(mark.share)))
                .ml(px(-metrics::SCALE_TICK / 2.0))
                .w(px(metrics::SCALE_TICK))
                .h(px(metrics::SCALE_TICK_HEIGHT))
                .bg(muted)
                .into_any_element()
        })
        .collect::<Vec<_>>();
    let labels = marks
        .into_iter()
        .map(|mark| label(ui, mark))
        .collect::<Vec<_>>();
    div()
        .relative()
        .w_full()
        .h(px(metrics::SCALE_HEIGHT))
        .child(
            div()
                .absolute()
                .top(px(metrics::SCALE_BAR_TOP))
                .left(px(0.))
                .w_full()
                .h(px(metrics::SCALE_BAR))
                .rounded_full()
                .bg(track),
        )
        .child(
            div()
                .absolute()
                .top(px(metrics::SCALE_BAR_TOP))
                .left(px(0.))
                .w(fraction(at))
                .h(px(metrics::SCALE_BAR))
                .rounded_full()
                .bg(accent),
        )
        .children(ticks)
        .child(
            div()
                .absolute()
                .top(px(metrics::SCALE_KNOB_TOP))
                .left(fraction(at))
                .ml(px(-metrics::SCALE_KNOB / 2.0))
                .size(px(metrics::SCALE_KNOB))
                .rounded_full()
                .bg(knob),
        )
        .children(labels)
        .into_any_element()
}
