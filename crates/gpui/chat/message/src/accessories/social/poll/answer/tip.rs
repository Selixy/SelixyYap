use gpui::{
    App, FontWeight, IntoElement, ParentElement, Stateful, StatefulInteractiveElement, Styled, div,
};
use selixyyap_chat_core::ChatEvent;
use selixyyap_core::{application::voter_key, voter_words::voter_text};
use selixyyap_gpui_kit::{color, metrics, place_above, pointed_bubble, theme};

use super::super::view::View;

pub(super) fn watched(
    button: Stateful<gpui::Div>,
    view: &View<'_>,
    answer: u64,
) -> Stateful<gpui::Div> {
    let (ctx, item) = (view.ctx.clone(), view.message.item.clone());
    button.on_hover(move |over: &bool, window, cx| {
        let hovered = over.then(|| (item.clone(), voter_key(answer)));
        ctx.emit(&ChatEvent::HoverReaction(hovered), window, cx);
    })
}

pub(super) fn tip(view: &View<'_>, answer: u64, cx: &App) -> Option<impl IntoElement + use<>> {
    let hover = view.ctx.hover.as_deref()?;
    if hover.item != view.message.item || hover.key != voter_key(answer) {
        return None;
    }
    let words = div()
        .text_center()
        .font_weight(FontWeight::NORMAL)
        .whitespace_normal()
        .text_color(color(theme(cx).muted))
        .child(voter_text(&hover.names, hover.count)?);
    let bubble = pointed_bubble(words, metrics::POLL_VOTERS_TIP_WIDTH, cx);
    Some(place_above(bubble, metrics::HOVER_TIP_GAP))
}
