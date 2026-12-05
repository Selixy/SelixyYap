use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::ChatMessage;
use selixyyap_markdown::{
    Body, link_emoji, notice, parse, plain_mentioned, with_emoji, with_places,
};

use super::Tone;

pub fn body_of(message: &ChatMessage, ctx: &ChatContext) -> Body {
    let mention = Tone::Mention.rgb();
    if let Some(told) = &message.notice {
        return notice(message, told, Tone::Text.rgb(), Tone::Muted.rgb());
    }
    if !message.formatted {
        return plain_mentioned(&message.body, &message.mentions, mention);
    }
    let mut body = parse(
        &message.body,
        &message.mentions,
        mention,
        &message.item,
        |index| ctx.is_revealed(&message.item, index),
    );
    with_places(&mut body, mention, &*ctx.places);
    with_emoji(&mut body, &message.emoji);
    link_emoji(&mut body, &message.emoji, |_| true);
    body
}
