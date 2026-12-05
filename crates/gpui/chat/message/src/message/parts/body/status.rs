use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::{
    chat::{ChatMessage, Delivery},
    i18n::tr,
    selixyyap_discord::message::EPHEMERAL,
};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use crate::common::*;

pub(super) fn delivery(message: &ChatMessage, cx: &App) -> Option<Div> {
    let theme = theme(cx);
    let (words, ink) = match message.delivery {
        Delivery::Sent => return None,
        Delivery::Sending if message.attachments.is_empty() || message.upload.is_some() => {
            return None;
        }
        Delivery::Sending => (tr("common.sending"), theme.muted),
        Delivery::Waiting => (
            tr("message.not_sent_yet_selixyyap_sends_it_when_the"),
            theme.muted,
        ),
        Delivery::Failed => (tr("message.not_sent"), theme.danger),
    };
    let status = div()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .text_color(color(ink))
        .child(words);
    Some(status)
}

pub(super) fn ephemeral(message: &ChatMessage, cx: &App) -> Option<Div> {
    if message.flags & EPHEMERAL == 0 {
        return None;
    }
    let status = line()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .text_color(color(theme(cx).muted))
        .child(Glyph::new(Icon::Eye).size(metrics::ICON_SMALL))
        .child(tr("message.only_you_can_see_this"));
    Some(status)
}
