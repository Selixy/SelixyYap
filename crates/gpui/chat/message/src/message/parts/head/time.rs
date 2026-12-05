use gpui::{
    AnyElement, App, Div, InteractiveElement, IntoElement, ParentElement, SharedString, Styled,
    StatefulInteractiveElement, div, px,
};
use selixyyap_core::clock;
use selixyyap_gpui_kit::{Tooltip, color, metrics, theme};

use crate::{common::*, message::row::Message};

fn label(text: SharedString, size: f32, cx: &App) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(metrics::LINE_HEIGHT))
        .text_color(color(theme(cx).muted))
        .whitespace_nowrap()
        .child(text)
}

pub(crate) fn sent(view: &Message, cx: &App) -> AnyElement {
    let message = &view.message;
    let text = view.ctx.clock.sent(message, clock::now_ms() / 1000);
    let row = label(text.into(), metrics::TIME_TEXT_SIZE, cx);
    if message.timestamp == 0 {
        return row.into_any_element();
    }
    let full = clock::long(message.timestamp, view.ctx.clock.twelve_hour);
    row.id(SharedString::from(format!("message-sent-{}", message.timestamp)))
        .tooltip(Tooltip::text(full))
        .into_any_element()
}

pub(crate) fn hover_time(view: &Message, cx: &App) -> Div {
    let message = &view.message;
    let text = if message.timestamp == 0 {
        message.time.clone()
    } else {
        clock::time_on(message.timestamp, view.ctx.clock.twelve_hour)
    };
    label(format!("[{text}]").into(), TINY_TEXT_SIZE, cx).flex().justify_end()
}
