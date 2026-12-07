use gpui::{App, Div, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{chat::ChatMessage, i18n::tr, text_preview::TextState};
use selixyyap_gpui_kit::{
    ButtonSize, Glyph, Icon, IconButton, Tooltip, border_subtle, color, metrics, theme,
};

use super::more::more;
use crate::{
    accessories::media::files::text::labels::{fold_label, size_label},
    common::*,
};

fn fold(message: &ChatMessage, ctx: &ChatContext, index: usize) -> Option<IconButton> {
    let TextState::Ready(preview) = &message.attachments[index].text else {
        return None;
    };
    let expanded = ctx.is_revealed(&message.item, TEXT_EXPANDED + index);
    let excerpt = preview.excerpt(expanded);
    if !excerpt.foldable {
        return None;
    }
    let icon = if expanded {
        Icon::ChevronUp
    } else {
        Icon::ChevronDown
    };
    let event = ChatEvent::Toggle {
        item: message.item.clone(),
        index: TEXT_EXPANDED + index,
    };
    let ctx = ctx.clone();
    let button = IconButton::new(("text-fold", index), icon)
        .secondary()
        .size(ButtonSize::Md)
        .glyph_size(metrics::ICON_MEDIUM)
        .tooltip(fold_label(expanded, &excerpt))
        .on_click(move |_, window, cx| ctx.emit(&event, window, cx))
        .mr(px(metrics::SPACE_XS));
    Some(button)
}

fn name(message: &ChatMessage, index: usize, cx: &App) -> Div {
    let theme = theme(cx);
    let attachment = &message.attachments[index];
    let size = attachment.size.map(|size| {
        div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .line_height(px(metrics::TEXT_PREVIEW_CODE_LINE))
            .text_color(color(theme.secondary))
            .child(size_label(size))
    });
    column()
        .flex_1()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme.text))
        .child(div().truncate().child(attachment.name.clone()))
        .children(size)
}

fn whole(message: &ChatMessage, ctx: &ChatContext, index: usize, cx: &App) -> impl IntoElement {
    let event = attachment_event(message, ctx, index);
    pressable(("text-whole", index), ctx, event)
        .ml(px(metrics::SPACE_MD))
        .tooltip(Tooltip::text(tr("text_preview.view_whole_file")))
        .child(
            Glyph::new(Icon::ExpandArrows)
                .size(metrics::ICON_SMALL)
                .color(color(theme(cx).text)),
        )
}

pub(crate) fn footer(message: &ChatMessage, ctx: &ChatContext, index: usize, cx: &App) -> Div {
    let ready = matches!(message.attachments[index].text, TextState::Ready(_));
    div()
        .flex()
        .items_center()
        .p(px(metrics::SPACE_SM))
        .border_t_1()
        .border_color(color(border_subtle(cx)))
        .bg(color(theme(cx).raised))
        .children(fold(message, ctx, index))
        .child(name(message, index, cx))
        .children(ready.then(|| whole(message, ctx, index, cx)))
        .child(more(message, ctx, index, cx))
}

pub(crate) fn whole_footer(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    cx: &App,
) -> Div {
    div()
        .flex()
        .items_center()
        .px(px(metrics::SPACE_MD))
        .pt(px(metrics::SPACE_MD))
        .child(name(message, index, cx))
        .child(more(message, ctx, index, cx))
}
