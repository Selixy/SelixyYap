use std::sync::Arc;

use gpui::{App, ElementId};
use selixyyap_chat_core::ChatContext;
use selixyyap_chat_text::{Look, RichText};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::{metrics, theme};
use selixyyap_markdown::{parse, with_emoji};

const LINE_RATIO: f32 = 1.3;

pub(super) fn markdown(
    id: impl Into<ElementId>,
    source: &str,
    message: &ChatMessage,
    ctx: &ChatContext,
    size: f32,
    cx: &App,
) -> RichText {
    let link = theme(cx).link.rgb_part();
    let mut body = parse(source, &[], link, &message.item, |_| true);
    with_emoji(&mut body, &message.emoji);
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
