use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{ChatMessage, VoiceMessage};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};
use selixyyap_look::voice_time;

use crate::common::*;

const BARS: usize = 40;
const BAR: f32 = 3.0;
const BAR_MIN: f32 = 3.0;
const BAR_MAX: f32 = 24.0;
const PLAY_BUTTON: f32 = 32.0;

fn waveform(samples: &[u8], cx: &App) -> Div {
    let ink = color(theme(cx).muted);
    let count = samples.len().min(BARS);
    let bars = (0..count).map(|bar| {
        let level = f32::from(samples[bar * samples.len() / count]) / f32::from(u8::MAX);
        div()
            .w(px(BAR))
            .h(px(BAR_MIN + level * (BAR_MAX - BAR_MIN)))
            .rounded_full()
            .bg(ink)
    });
    line()
        .flex_1()
        .gap(px(ROW_PADDING))
        .h(px(BAR_MAX))
        .children(bars)
}

pub(super) fn voice(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    recording: &VoiceMessage,
    cx: &App,
) -> AnyElement {
    let theme = theme(cx);
    let event = attachment_event(message, ctx, index);
    let sign = Glyph::new(Icon::Play).size(metrics::ICON_SMALL);
    let play = div()
        .size(px(PLAY_BUTTON))
        .rounded_full()
        .bg(color(theme.accent))
        .flex()
        .items_center()
        .justify_center()
        .child(sign.color(color(theme.on_accent)));
    let face = panel(cx)
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .w_full()
        .p(px(metrics::SPACE_XS))
        .child(play)
        .child(waveform(&recording.waveform, cx))
        .child(
            div()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .text_color(color(theme.secondary))
                .child(voice_time(recording.duration_ms)),
        );
    pressable(("voice", index), ctx, event)
        .w_full()
        .max_w(px(BLOCK_WIDTH))
        .py(px(ROW_PADDING))
        .child(face)
        .into_any_element()
}
