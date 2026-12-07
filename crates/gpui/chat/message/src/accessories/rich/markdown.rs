use std::sync::Arc;

use gpui::{App, ElementId};
use selixyyap_chat_core::ChatContext;
use selixyyap_chat_text::{Look, RichText, Tone};
use selixyyap_core::{chat::ChatMessage, mention::Mentioned};
use selixyyap_gpui_kit::metrics;
use selixyyap_markdown::{Body, parse, with_emoji};

const LINE_RATIO: f32 = 1.3;

pub(crate) fn markdown(
    id: impl Into<ElementId>,
    source: &str,
    message: &ChatMessage,
    ctx: &ChatContext,
    size: f32,
    cx: &App,
) -> RichText {
    mentioning(id, (source, &[]), message, ctx, size, cx)
}

pub(crate) fn mentioning(
    id: impl Into<ElementId>,
    (source, mentions): (&str, &[Mentioned]),
    message: &ChatMessage,
    ctx: &ChatContext,
    size: f32,
    cx: &App,
) -> RichText {
    rich(id, body(source, mentions, message), ctx, size, cx)
}

pub(crate) fn flush_markdown(
    id: impl Into<ElementId>,
    source: &str,
    message: &ChatMessage,
    ctx: &ChatContext,
    cx: &App,
) -> RichText {
    let mut body = body(source, &[], message);
    if let Some(first) = body.parts.first_mut() {
        first.margin = 0.0;
    }
    rich(id, body, ctx, metrics::TEXT_SIZE, cx)
}

fn body(source: &str, mentions: &[Mentioned], message: &ChatMessage) -> Body {
    let mention = Tone::Mention.rgb();
    let mut body = parse(source, mentions, mention, &message.item, |_| true);
    with_emoji(&mut body, &message.emoji);
    body.jumbo = false;
    body
}

fn rich(id: impl Into<ElementId>, body: Body, ctx: &ChatContext, size: f32, cx: &App) -> RichText {
    let line_height = if size < metrics::TEXT_SIZE {
        (size * LINE_RATIO).round()
    } else {
        metrics::LINE_HEIGHT
    };
    let look = Look {
        size,
        line_height,
        ..Look::message(cx)
    };
    RichText::new(id, Arc::new(body), ctx.clone(), look)
}
