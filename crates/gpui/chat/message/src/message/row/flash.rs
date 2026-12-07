use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Hsla, IntoElement, ParentElement,
    Styled, div, ease_in_out, px,
};
use selixyyap_gpui_kit::{brand_text_color, metrics, theme};

use super::message::Message;
use crate::common::*;

const RISE_MS: f32 = 200.0;
const HOLD_MS: f32 = 2000.0;
const FADE_MS: f32 = 600.0;
const PULSE_MS: f32 = 600.0;
const PULSE_STEPS: f32 = 5.0;

fn ground(ms: f32) -> f32 {
    if ms < RISE_MS {
        ease_in_out(ms / RISE_MS)
    } else if ms < HOLD_MS {
        1.0
    } else {
        1.0 - ease_in_out(((ms - HOLD_MS) / FADE_MS).min(1.0))
    }
}

fn overlay(ms: f32) -> f32 {
    if ms >= PULSE_MS {
        return ground(ms);
    }
    let step = PULSE_MS / PULSE_STEPS;
    let index = (ms / step).floor();
    let within = ease_in_out((ms - index * step) / step);
    let rising = index as u32 % 2 == 1;
    if index >= PULSE_STEPS - 1.0 {
        1.0
    } else if rising {
        within
    } else {
        1.0 - within
    }
}

fn layer(ms: f32, shade: Hsla, bar: Hsla) -> Div {
    let shown = overlay(ms);
    let top = div()
        .absolute()
        .inset_0()
        .rounded_r(px(metrics::RADIUS_XS))
        .bg(shade.opacity(shown))
        .border_l(px(BAR_WIDTH))
        .border_color(bar.opacity(shown));
    div()
        .absolute()
        .inset_0()
        .rounded_r(px(metrics::RADIUS_XS))
        .bg(shade.opacity(ground(ms)))
        .child(top)
}

impl Message {
    pub fn flash(mut self, flash: Option<u64>) -> Self {
        self.flash = flash;
        self
    }
}

pub(super) fn flash(sequence: u64, cx: &App) -> AnyElement {
    let shade = tint(theme(cx).accent, REPLY_ALPHA);
    let bar = brand_text_color(cx);
    let total = HOLD_MS + FADE_MS;
    let animation = Animation::new(Duration::from_millis(total as u64));
    layer(0.0, shade, bar)
        .with_animation(
            ElementId::NamedInteger("message-flash".into(), sequence),
            animation,
            move |_, delta| layer(delta * total, shade, bar),
        )
        .into_any_element()
}
