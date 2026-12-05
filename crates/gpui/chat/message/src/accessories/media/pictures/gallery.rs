use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Styled, div, px, relative};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{Attachment, ChatMessage, Placement};
use selixyyap_gpui_kit::metrics;

use super::{
    cell::cell,
    layout::{Block, mosaic},
    size::{natural, thumbnail_size},
};
use crate::common::*;

const SOLO_SHARE: f32 = 2.0 / 3.0;

pub(crate) fn is_picture(attachment: &Attachment) -> bool {
    attachment.image || attachment.video
}

pub(crate) fn gallery(
    message: &ChatMessage,
    ctx: &ChatContext,
    placement: Placement,
    cx: &App,
) -> Option<AnyElement> {
    let items: Vec<usize> = (0..message.attachments.len())
        .filter(|&index| {
            let attachment = &message.attachments[index];
            attachment.placement == placement && is_picture(attachment)
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    let tile = |index: usize| cell(message, ctx, index, cx);
    let blocks = mosaic(&items)
        .into_iter()
        .map(|block| arranged(block, message, &tile));
    let shown = column()
        .w_full()
        .max_w(px(MEDIA_WIDTH))
        .gap(px(metrics::SPACE_XXS))
        .py(px(metrics::SPACE_XXS))
        .children(blocks);
    Some(shown.into_any_element())
}

fn arranged(block: Block, message: &ChatMessage, tile: &dyn Fn(usize) -> Div) -> Div {
    match block {
        Block::Single(index) => {
            let (width, height) = natural(message, &message.attachments[index]);
            let mut single = tile(index).w(px(width as f32)).max_w_full();
            single.style().aspect_ratio = Some(width as f32 / height as f32);
            single
        }
        Block::Split { solo, duo } => {
            let side = column()
                .flex_basis(relative(1.0 - SOLO_SHARE))
                .gap(px(metrics::SPACE_XXS))
                .children(duo.map(|index| tile(index).flex_1()));
            div()
                .flex()
                .gap(px(metrics::SPACE_XXS))
                .h(px(MEDIA_HEIGHT))
                .child(tile(solo).flex_basis(relative(SOLO_SHARE)))
                .child(side)
        }
        Block::Row { height, items } => div()
            .flex()
            .gap(px(metrics::SPACE_XXS))
            .h(px(height))
            .children(
                items
                    .into_iter()
                    .map(|index| tile(index).flex_1().min_w_0()),
            ),
    }
}

pub(crate) fn thumbnail(
    message: &ChatMessage,
    ctx: &ChatContext,
    placement: Placement,
    cx: &App,
) -> Option<AnyElement> {
    let index = message
        .attachments
        .iter()
        .position(|file| file.placement == placement)?;
    let (width, height) = thumbnail_size(&message.attachments[index]);
    let shown = cell(message, ctx, index, cx)
        .flex_none()
        .w(px(width as f32))
        .h(px(height as f32));
    Some(shown.into_any_element())
}
