use selixyyap_chat_core::ChatContext;
use selixyyap_chat_text::body_of;
use selixyyap_core::{chat::ChatMessage, clock};

const NO_BREAK: char = '\u{a0}';

pub fn copy_heading(message: &ChatMessage, ctx: &ChatContext) -> String {
    let tag = message
        .tag
        .as_ref()
        .map(|tag| format!("{NO_BREAK}[{}],{NO_BREAK}", tag.text))
        .unwrap_or_default();
    let time = ctx.clock.sent(message, clock::now_ms() / 1000);
    format!("{}{tag} \u{2014} {time}", message.author)
}

pub fn copy_text(message: &ChatMessage, ctx: &ChatContext, headed: bool) -> String {
    let body = body_of(message, ctx).copied();
    if headed {
        copy_heading(message, ctx) + "\n" + &body
    } else {
        body
    }
}
