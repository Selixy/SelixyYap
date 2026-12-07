use gpui::{
    App, Div, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement, Styled, px,
};
use selixyyap_chat_core::{ChatContext, ChatEvent, Surface};
use selixyyap_core::{
    chat::{ChatMessage, Delivery, Fetch},
    i18n::tr,
};
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, card_rest, color, favorite_color, metrics, theme};

use super::frame::HOVERED_MEDIA;
use crate::common::*;

pub(super) fn star(
    message: &ChatMessage,
    ctx: &ChatContext,
    index: usize,
    cx: &App,
) -> Option<Stateful<Div>> {
    let attachment = &message.attachments[index];
    let gif = attachment.gif.as_ref()?;
    let shown = message.delivery == Delivery::Sent
        && ctx.surface != Surface::Preview
        && attachment.fetch != Fetch::Locked
        && !covered(message, ctx, index);
    if !shown {
        return None;
    }
    let starred = ctx.starred.contains(&gif.url);
    let (icon, ink, label) = match starred {
        true => (
            Icon::StarFilled,
            favorite_color(),
            "common.remove_from_favorites",
        ),
        false => (
            Icon::StarOutline,
            color(theme(cx).text),
            "common.add_to_favorites",
        ),
    };
    let event = ChatEvent::FavoriteGif {
        item: message.item.clone(),
        index,
    };
    let button = pressable(("gif-star", index), ctx, event)
        .group("gif-star")
        .absolute()
        .top(px(metrics::GIF_STAR_INSET))
        .left(px(metrics::GIF_STAR_INSET))
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::BUTTON_SM))
        .rounded(px(metrics::GIF_STAR_RADIUS))
        .bg(color(card_rest(cx)))
        .invisible()
        .group_hover(HOVERED_MEDIA, |style| style.visible())
        .tooltip(Tooltip::text(tr(label)))
        .child(
            Glyph::new(icon)
                .size(metrics::ICON_MEDIUM)
                .color(ink)
                .group_hover("gif-star", favorite_color()),
        );
    Some(button)
}
