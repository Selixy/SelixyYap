use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{
    chat::{ChatMessage, Embed},
    links::leave,
};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::{
    accessories::rich::{inked, mentioning},
    common::*,
};

fn words(text: &str, size: f32) -> Option<gpui::Div> {
    (!text.is_empty()).then(|| div().text_size(px(size)).child(text.to_owned()))
}

fn title(
    message: &ChatMessage,
    ctx: &ChatContext,
    place: usize,
    embed: &Embed,
    cx: &App,
) -> Option<AnyElement> {
    if embed.title.is_empty() {
        return None;
    }
    let ink = color(match embed.url.is_empty() {
        true => theme(cx).text,
        false => theme(cx).link,
    });
    let id = SharedString::from(format!("embed-{place}-title"));
    let words = inked(id, &embed.title, message, ctx, ink, cx);
    let title = div().font_weight(FontWeight::SEMIBOLD).child(words);
    if embed.url.is_empty() {
        return Some(title.into_any_element());
    }
    let event = ChatEvent::Url(leave(&embed.title, &embed.url).into_owned());
    let link = pressable(("embed-title", place), ctx, event).child(title);
    Some(link.into_any_element())
}

pub(super) fn head(
    message: &ChatMessage,
    ctx: &ChatContext,
    place: usize,
    embed: &Embed,
    cx: &App,
) -> Vec<AnyElement> {
    let provider = words(&embed.provider, metrics::TIME_TEXT_SIZE);
    let author = words(&embed.author, metrics::SMALL_TEXT_SIZE)
        .map(|author| author.font_weight(FontWeight::SEMIBOLD));
    let description = (!embed.description.is_empty()).then(|| {
        let id = SharedString::from(format!("embed-{place}-description"));
        let size = metrics::SMALL_TEXT_SIZE;
        let words = (embed.description.as_str(), &embed.description_mentions[..]);
        mentioning(id, words, message, ctx, size, cx).into_any_element()
    });
    [
        provider.map(IntoElement::into_any_element),
        author.map(IntoElement::into_any_element),
        title(message, ctx, place, embed, cx),
        description,
    ]
    .into_iter()
    .flatten()
    .collect()
}
