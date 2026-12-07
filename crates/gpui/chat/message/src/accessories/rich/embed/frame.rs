use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{ChatMessage, Embed, Placement};
use selixyyap_gpui_kit::{
    border_subtle, border_wash_color, color, embed_ground_color, metrics, rgb_color,
};
use selixyyap_theme::backdrop::NORMAL_BORDER_WASH;

use super::{fields::fields, head::head};
use crate::{
    accessories::media::{gallery, thumbnail},
    common::*,
};

const EMBED_BAR: f32 = 4.0;
const EMBED_LINE: f32 = 1.0;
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
            .line_height(px(metrics::TINY_LINE_HEIGHT))
            .font_weight(FontWeight::MEDIUM)
            .child(embed.footer.clone())
    });
    let bar = embed
        .color
        .map_or_else(|| border_wash_color(NORMAL_BORDER_WASH, cx), rgb_color);
    let outline = div()
        .absolute()
        .inset_0()
        .border_t(px(EMBED_LINE))
        .border_r(px(EMBED_LINE))
        .border_b(px(EMBED_LINE))
        .border_color(color(border_subtle(cx)))
        .rounded_r(px(metrics::RADIUS_XS));
    let card = column()
        .max_w(px(EMBED_WIDTH))
        .gap(px(metrics::SPACE_XS))
        .relative()
        .pt(px(EMBED_PAD_TOP + EMBED_LINE))
        .pl(px(EMBED_PAD_LEFT))
        .pr(px(EMBED_PAD_RIGHT + EMBED_LINE))
        .pb(px(EMBED_PAD_BOTTOM + EMBED_LINE))
        .bg(embed_ground_color(cx))
        .border_l(px(EMBED_BAR))
        .border_color(bar)
        .rounded(px(metrics::RADIUS_XS))
        .child(top)
        .children(gallery(message, ctx, Placement::Embed(place), cx))
        .children(footer)
        .child(outline);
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
