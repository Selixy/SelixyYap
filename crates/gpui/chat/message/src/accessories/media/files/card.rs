use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::{
    chat::{Attachment, ChatMessage, Placement, file_size},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::{
    text::{previewed, text_file},
    voice::voice,
};
use crate::{accessories::media::is_picture, common::*};

fn card(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    attachment: &Attachment,
    cx: &App,
) -> AnyElement {
    let theme = theme(cx);
    let name = if covered(message, ctx, index) {
        tr("common.spoiler").to_owned()
    } else {
        attachment.name.clone()
    };
    let size = attachment.size.map(|size| {
        div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .text_color(color(theme.muted))
            .child(file_size(size))
    });
    let words = column()
        .flex_1()
        .child(div().truncate().text_color(color(theme.link)).child(name))
        .children(size);
    let face = panel(cx)
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .w_full()
        .p(px(metrics::SPACE_XS))
        .child(
            Glyph::new(Icon::File)
                .size(FILE_ICON)
                .color(color(theme.secondary)),
        )
        .child(words)
        .child(
            Glyph::new(Icon::Download)
                .size(metrics::ICON_MEDIUM)
                .color(color(theme.secondary)),
        );
    let event = attachment_event(message, ctx, index);
    pressable(("file", index), ctx, event)
        .w_full()
        .max_w(px(BLOCK_WIDTH))
        .py(px(ROW_PADDING))
        .child(face)
        .into_any_element()
}

pub(crate) fn files(
    message: &ChatMessage,
    ctx: &ChatContext,
    placement: Placement,
    cx: &App,
) -> Vec<AnyElement> {
    let found = message
        .attachments
        .iter()
        .enumerate()
        .filter(|(_, file)| file.placement == placement && !is_picture(file));
    found
        .enumerate()
        .map(|(place, (index, attachment))| match &message.voice {
            Some(recording) if place == 0 && placement == Placement::Message => {
                voice(message, ctx, index, recording, cx)
            }
            _ if previewed(message, ctx, index) => text_file(message, ctx, index, cx),
            _ => card(message, ctx, index, attachment, cx),
        })
        .collect()
}
