use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{
    chat::{ChatMessage, Embed},
    links::leave,
};
use selixyyap_gpui_kit::{color, metrics, theme};

use crate::{accessories::rich::markdown::markdown, common::*};

fn words(text: &str, size: f32) -> Option<gpui::Div> {
    (!text.is_empty()).then(|| div().text_size(px(size)).child(text.to_owned()))
}

fn title(ctx: &ChatContext, place: usize, embed: &Embed, cx: &App) -> Option<AnyElement> {
    let title = words(&embed.title, metrics::TEXT_SIZE)?.font_weight(FontWeight::SEMIBOLD);
    if embed.url.is_empty() {
        return Some(title.into_any_element());
    }
    let event = ChatEvent::Url(leave(&embed.title, &embed.url).into_owned());
    let link = pressable(("embed-title", place), ctx, event)
        .text_color(color(theme(cx).link))
        .child(title);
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
        markdown(id, &embed.description, message, ctx, size, cx).into_any_element()
    });
    [
        provider.map(IntoElement::into_any_element),
        author.map(IntoElement::into_any_element),
        title(ctx, place, embed, cx),
        description,
    ]
    .into_iter()
    .flatten()
    .collect()
}
