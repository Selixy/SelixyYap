use std::sync::Arc;

use gpui::{AnyElement, App, Hsla, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_text::{Look, RichText, body_of};
use selixyyap_core::{
    chat::{ChatMessage, Delivery},
    i18n::{self, tr},
    selixyyap_discord::message::LOADING,
};
use selixyyap_gpui_kit::{color, metrics, theme};
use selixyyap_markdown::{Body, notice};

use crate::{common::*, message::row::Message};

fn ink(message: &ChatMessage, cx: &App) -> Hsla {
    let theme = theme(cx);
    if message.delivery == Delivery::Failed {
        color(theme.danger)
    } else if message.deleted || message.delivery != Delivery::Sent {
        color(theme.muted)
    } else if message.notice.is_some() {
        color(theme.secondary)
    } else {
        color(theme.text)
    }
}

fn laid(view: &Message, cx: &App) -> Body {
    let theme = theme(cx);
    match &view.message.notice {
        Some(told) => notice(
            &view.message,
            told,
            theme.text.rgb_part(),
            theme.muted.rgb_part(),
        ),
        None => body_of(&view.message, &view.ctx),
    }
}

fn thinking(message: &ChatMessage, cx: &App) -> AnyElement {
    div()
        .italic()
        .text_color(color(theme(cx).muted))
        .child(i18n::fill(tr("message.is_thinking"), &[&message.author]))
        .into_any_element()
}

pub(super) fn edited_alone(view: &Message, cx: &App) -> Option<AnyElement> {
    let message = &view.message;
    let alone = message.edited && message.notice.is_none() && message.flags & LOADING == 0;
    (alone && laid(view, cx).is_blank()).then(|| {
        div()
            .mt(px(metrics::SPACE_XXS))
            .h(px(EDITED_LINE_HEIGHT))
            .line_height(px(EDITED_LINE_HEIGHT))
            .text_size(px(EDITED_TEXT_SIZE))
            .text_color(color(theme(cx).muted))
            .child(tr("message.edited"))
            .into_any_element()
    })
}

pub(super) fn text(view: &Message, cx: &App) -> Option<AnyElement> {
    let message = &view.message;
    if message.flags & LOADING != 0 {
        return Some(thinking(message, cx));
    }
    let body = laid(view, cx);
    let edited = (message.edited && message.notice.is_none()).then(|| tr("message.edited"));
    let muted = color(theme(cx).muted);
    if body.is_blank() {
        return None;
    }
    let look = Look {
        ink: ink(message, cx),
        line_height: metrics::LINE_HEIGHT,
        ..Look::message(cx)
    };
    let mut rich = RichText::new("body", Arc::new(body), view.ctx.clone(), look);
    if let Some(edited) = edited {
        rich = rich.tail(edited, muted);
    }
    Some(rich.into_any_element())
}
