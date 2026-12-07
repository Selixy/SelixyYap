use gpui::{App, ElementId, Hsla};
use selixyyap_chat_core::ChatContext;
use selixyyap_chat_text::{Look, RichText};
use selixyyap_core::chat::ChatMessage;
use selixyyap_gpui_kit::metrics;

use super::markdown::markdown;

pub(crate) fn inked(
    id: impl Into<ElementId>,
    source: &str,
    message: &ChatMessage,
    ctx: &ChatContext,
    ink: Hsla,
    cx: &App,
) -> RichText {
    let look = Look {
        ink,
        ..Look::message(cx)
    };
    markdown(id, source, message, ctx, metrics::TEXT_SIZE, cx).look(look)
}
