mod media;
mod rich;
mod social;

use gpui::{AnyElement, App};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{ChatMessage, Placement};

pub(crate) fn accessories(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Vec<AnyElement> {
    let mut shown = media::files(message, ctx, Placement::Message, cx);
    shown.extend(media::gallery(message, ctx, Placement::Message, cx));
    shown.extend(media::stickers(message, ctx));
    shown.extend(social::poll(message, ctx, cx));
    shown.extend(rich::embeds(message, ctx, cx));
    shown.extend(rich::cards(message, ctx, cx));
    shown.extend(social::thread(message, ctx, cx));
    shown.extend(social::reactions(message, ctx, cx));
    shown
}
