use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::{ChatContext, ChatEvent, Surface};
use selixyyap_core::{
    chat::{ChatMessage, ThreadLink},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Glyph, Icon, RichText, color, metrics, theme};

use crate::common::*;

fn detail(thread: &ThreadLink) -> Option<String> {
    let count = thread.messages.map(|count| match count {
        0 => tr("message.no_messages_yet").to_owned(),
        count => i18n::trn("{n} message", "{n} messages", count as usize),
    });
    match (count, thread.archived) {
        (Some(count), true) => Some(i18n::fill(tr("message.archived_2"), &[&count])),
        (Some(count), false) => Some(count),
        (None, true) => Some(tr("message.archived").to_owned()),
        (None, false) => None,
    }
}

pub(crate) fn thread(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Option<AnyElement> {
    let thread = message.thread.as_ref()?;
    if ctx.surface == Surface::Thread {
        return None;
    }
    let theme = theme(cx);
    let name = div()
        .min_w_0()
        .truncate()
        .font_weight(FontWeight::BOLD)
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .child(RichText::new(thread.name.clone()));
    let detail = detail(thread).map(|detail| {
        div()
            .flex_none()
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .text_color(color(theme.link))
            .child(detail)
    });
    let face = panel(cx)
        .flex()
        .items_center()
        .gap(px(metrics::SPACE_XS))
        .w_full()
        .p(px(metrics::SPACE_XS))
        .child(
            Glyph::new(Icon::Thread)
                .size(metrics::ICON_MEDIUM)
                .color(color(theme.muted)),
        )
        .child(
            line()
                .flex_1()
                .min_w_0()
                .gap(px(metrics::SPACE_XS))
                .child(name)
                .children(detail),
        )
        .child(
            Glyph::new(Icon::ChevronRight)
                .size(metrics::ICON_SMALL)
                .color(color(theme.muted)),
        );
    let event = ChatEvent::Thread(thread.room.clone());
    let bar = pressable("thread", ctx, event)
        .w_full()
        .max_w(px(BLOCK_WIDTH))
        .py(px(ROW_PADDING))
        .child(face);
    Some(bar.into_any_element())
}
