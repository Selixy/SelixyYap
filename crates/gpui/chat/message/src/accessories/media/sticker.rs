use gpui::{AnyElement, Corners, IntoElement, ObjectFit, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{ChatMessage, Placement};
use selixyyap_gpui_kit::{Motion, animated};

use crate::common::*;

const STICKER: f32 = 160.0;

pub(crate) fn stickers(message: &ChatMessage, ctx: &ChatContext) -> Vec<AnyElement> {
    message
        .attachments
        .iter()
        .enumerate()
        .filter(|(_, attachment)| attachment.placement == Placement::Sticker)
        .map(|(index, attachment)| {
            let event = attachment_event(message, ctx, index);
            let shown = match preview(ctx, message, index) {
                Some(picture) => animated(
                    ("sticker-picture", index),
                    Motion::Sticker,
                    picture,
                    ObjectFit::Contain,
                    Corners::default(),
                )
                .into_any_element(),
                None => div().child(attachment.name.clone()).into_any_element(),
            };
            pressable(("sticker", index), ctx, event)
                .size(px(STICKER))
                .child(shown)
                .into_any_element()
        })
        .collect()
}
