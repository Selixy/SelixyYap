use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{ChatMessage, Embed, Placement};
use selixyyap_gpui_kit::{color, metrics, rgb_color, theme};

use super::{fields::fields, head::head};
use crate::{
    accessories::media::{gallery, thumbnail},
    common::*,
};

const EMBED_BAR: f32 = 4.0;
const EMBED_WIDTH: f32 = 520.0;
const EMBED_PAD_TOP: f32 = 10.0;
const EMBED_PAD_LEFT: f32 = 12.0;
const EMBED_PAD_RIGHT: f32 = 16.0;
const EMBED_PAD_BOTTOM: f32 = 16.0;

fn embed(
    message: &ChatMessage,
    ctx: &ChatContext,
    place: usize,
    embed: &Embed,
    cx: &App,
) -> AnyElement {
    let theme = theme(cx);
    let mut words = column()
        .flex_grow()
        .min_w_0()
        .gap(px(metrics::SPACE_XS))
        .children(head(message, ctx, place, embed, cx));
    words = words.children(fields(message, ctx, place, embed, cx));
    let top = div()
        .flex()
        .items_start()
        .gap(px(metrics::SPACE_MD))
        .child(words)
        .children(thumbnail(message, ctx, Placement::Thumbnail(place), cx));
    let footer = (!embed.footer.is_empty()).then(|| {
        div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .child(embed.footer.clone())
    });
    let bar = embed.color.map_or(color(theme.edge), rgb_color);
    let card = column()
        .max_w(px(EMBED_WIDTH))
        .gap(px(metrics::SPACE_XS))
        .pt(px(EMBED_PAD_TOP))
        .pl(px(EMBED_PAD_LEFT))
        .pr(px(EMBED_PAD_RIGHT))
        .pb(px(EMBED_PAD_BOTTOM))
        .bg(color(theme.raised))
        .border_l(px(EMBED_BAR))
        .border_color(bar)
        .rounded(px(metrics::RADIUS_XS))
        .child(top)
        .children(gallery(message, ctx, Placement::Embed(place), cx))
        .children(footer);
    column()
        .items_start()
        .w_full()
        .py(px(ROW_PADDING))
        .child(card)
        .into_any_element()
}

pub(crate) fn embeds(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Vec<AnyElement> {
    message
        .embeds
        .iter()
        .enumerate()
        .map(|(place, found)| embed(message, ctx, place, found, cx))
        .collect()
}
