use gpui::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::chat::{ChatMessage, Embed, EmbedField};
use selixyyap_gpui_kit::metrics;

use crate::{
    accessories::rich::markdown::{markdown, mentioning},
    common::*,
};

const PER_ROW: usize = 3;

fn cell(
    message: &ChatMessage,
    ctx: &ChatContext,
    key: String,
    field: &EmbedField,
    cx: &App,
) -> Div {
    let size = metrics::SMALL_TEXT_SIZE;
    let name = SharedString::from(format!("{key}-name"));
    let value = SharedString::from(format!("{key}-value"));
    column()
        .flex_1()
        .child(div().font_weight(FontWeight::SEMIBOLD).child(markdown(
            name,
            &field.name,
            message,
            ctx,
            size,
            cx,
        )))
        .child(mentioning(
            value,
            (&field.value, &field.value_mentions),
            message,
            ctx,
            size,
            cx,
        ))
}

pub(super) fn fields(
    message: &ChatMessage,
    ctx: &ChatContext,
    place: usize,
    embed: &Embed,
    cx: &App,
) -> Option<Div> {
    if embed.fields.is_empty() {
        return None;
    }
    let numbered: Vec<(usize, &EmbedField)> = embed.fields.iter().enumerate().collect();
    let rows = numbered
        .chunk_by(|(_, before), (_, after)| before.inline && after.inline)
        .flat_map(|run| run.chunks(PER_ROW))
        .map(|row| {
            let cells = row.iter().map(|&(index, field)| {
                let key = format!("embed-{place}-field-{index}");
                cell(message, ctx, key, field, cx)
            });
            div().flex().gap(px(metrics::SPACE_XS)).children(cells)
        });
    Some(column().gap(px(metrics::SPACE_XS)).children(rows))
}
