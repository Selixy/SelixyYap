use selixyyap_core::chat::{Attachment, ChatMessage, Placement, fit};

use crate::common::*;

const TALL_PROVIDER: &str = "TikTok";
const SHORTS_PROVIDER: &str = "YouTube";

fn embed_limits(message: &ChatMessage, place: usize, side: (u32, u32)) -> (f32, f32) {
    let provider = message
        .embeds
        .get(place)
        .map_or("", |embed| embed.provider.as_str());
    let portrait = side.1 > side.0;
    let tall = provider == TALL_PROVIDER || (portrait && provider == SHORTS_PROVIDER);
    let height = if tall {
        EMBED_TALL_MEDIA_HEIGHT
    } else {
        EMBED_MEDIA_HEIGHT
    };
    (EMBED_MEDIA_WIDTH, height)
}

fn limits(message: &ChatMessage, attachment: &Attachment, side: (u32, u32)) -> (f32, f32) {
    match attachment.placement {
        Placement::Embed(place) => embed_limits(message, place, side),
        _ => (MEDIA_WIDTH, MEDIA_HEIGHT),
    }
}

fn known(attachment: &Attachment) -> (u32, u32) {
    let preview = attachment
        .preview
        .as_ref()
        .map(|picture| (picture.width, picture.height));
    let unknown = (UNKNOWN_MEDIA as u32, UNKNOWN_MEDIA as u32);
    attachment
        .dimensions
        .filter(|side| side.0 > 0 && side.1 > 0)
        .or(preview)
        .unwrap_or(unknown)
}

pub(super) fn natural(message: &ChatMessage, attachment: &Attachment) -> (u32, u32) {
    let side = known(attachment);
    let (width, height) = limits(message, attachment, side);
    fit(side.0, side.1, width as u32, height as u32)
}

pub(super) fn thumbnail_size(attachment: &Attachment) -> (u32, u32) {
    let side = known(attachment);
    fit(side.0, side.1, THUMBNAIL as u32, THUMBNAIL as u32)
}
