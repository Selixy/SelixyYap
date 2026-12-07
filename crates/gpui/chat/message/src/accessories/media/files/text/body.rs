use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::{
    chat::ChatMessage,
    text_preview::{TextState, markdown_blocks, markdown_name},
};
use selixyyap_gpui_kit::{Spinner, base_lower, border_subtle, code_family, color, metrics, theme};

use super::labels::notice;
use crate::{accessories::rich::flush_markdown, common::*};

#[derive(IntoElement)]
struct Code {
    text: SharedString,
    wrap: bool,
}

impl RenderOnce for Code {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .p(px(metrics::SPACE_XS))
            .m(px(metrics::SPACE_XS))
            .mb_0()
            .when_some(code_family(window), |code, family| code.font_family(family))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::TEXT_PREVIEW_CODE_LINE))
            .text_color(color(theme(cx).secondary))
            .when(!self.wrap, |code| code.whitespace_nowrap())
            .child(self.text)
    }
}

fn rendered(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    (source, notice): (&str, Option<String>),
    cx: &App,
) -> AnyElement {
    let blocks = markdown_blocks(source)
        .into_iter()
        .enumerate()
        .map(|(place, block)| {
            if block.trim() == "---" {
                return div()
                    .mt(px(metrics::SPACE_XS))
                    .h(px(metrics::BORDER))
                    .bg(color(border_subtle(cx)));
            }
            let name = format!("text-markdown-{index}-{place}");
            let id = ElementId::from(SharedString::from(name));
            let heading = block.starts_with('#');
            div()
                .when(place > 0, |part| part.mt(px(metrics::SPACE_XS)))
                .when(heading && place > 0, |part| part.mt(px(metrics::SPACE_MD)))
                .child(flush_markdown(id, block, message, ctx, cx))
        });
    column()
        .px(px(metrics::SPACE_MD))
        .py(px(metrics::SPACE_XS))
        .children(blocks)
        .children(notice.map(|words| {
            div()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .text_color(color(theme(cx).muted))
                .child(words)
        }))
        .into_any_element()
}

fn content(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    whole: bool,
    cx: &App,
) -> AnyElement {
    let attachment = &message.attachments[index];
    let TextState::Ready(preview) = &attachment.text else {
        return div()
            .flex()
            .justify_center()
            .py(px(metrics::SPACE_XL))
            .child(Spinner::new(("text-loading", index)))
            .into_any_element();
    };
    let on = |flag: usize| ctx.is_revealed(&message.item, flag + index);
    let mut excerpt = preview.excerpt(on(TEXT_EXPANDED));
    if whole {
        excerpt.text = &preview.content;
        excerpt.hidden_lines = None;
    }
    let notice = notice(&excerpt);
    if markdown_name(&attachment.name) && !on(TEXT_SOURCE) {
        let words = notice.map(|(_, words)| words);
        return rendered(message, ctx, index, (excerpt.text, words), cx);
    }
    let mut text = excerpt.text.replace('\t', "    ");
    if let Some((lead, words)) = notice {
        text = format!("{text}{lead} {words}");
    }
    Code {
        text: text.into(),
        wrap: !on(TEXT_NOWRAP),
    }
    .into_any_element()
}

pub(super) fn body(message: &ChatMessage, ctx: &ChatContext, index: usize, cx: &App) -> AnyElement {
    let expanded = ctx.is_revealed(&message.item, TEXT_EXPANDED + index);
    let folded_code = !expanded
        && (!markdown_name(&message.attachments[index].name)
            || ctx.is_revealed(&message.item, TEXT_SOURCE + index));
    let height = if folded_code {
        metrics::TEXT_PREVIEW_COLLAPSED_HEIGHT
    } else {
        metrics::TEXT_PREVIEW_MAX_HEIGHT
    };
    let area = div()
        .id(SharedString::from(format!(
            "text-body-{}-{index}",
            message.item
        )))
        .min_h(px(metrics::TEXT_PREVIEW_MIN_HEIGHT))
        .max_h(px(height))
        .child(content(message, ctx, index, false, cx));
    if expanded {
        area.overflow_y_scroll().into_any_element()
    } else {
        area.overflow_hidden().into_any_element()
    }
}

pub(super) fn whole_body(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    cx: &App,
) -> AnyElement {
    div()
        .id(("text-whole-body", index))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .bg(color(base_lower(cx)))
        .child(content(message, ctx, index, true, cx))
        .into_any_element()
}
