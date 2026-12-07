use gpui::{
    Context, Div, Entity, InteractiveElement, IntoElement, ParentElement, ScrollHandle,
    ScrollWheelEvent, Styled, div, prelude::FluentBuilder, px,
};
use selixyyap_chat::ChatContext;
use selixyyap_core::application::ReactionsWindow;
use selixyyap_gpui_kit::{Scrollbar, Scroller, border_wash_color, metrics};
use selixyyap_gpui_session::Session;
use selixyyap_theme::backdrop::BORDER_WASH;

use super::{
    columns::{answers, tabs},
    dialog::Reactions,
    people::people,
};
use crate::common::Host;

fn list(
    window: &ReactionsWindow,
    scroll: &ScrollHandle,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> Div {
    let height = match window.poll {
        true => metrics::POLL_VOTERS_LIST_HEIGHT,
        false => metrics::REACTIONS_LIST_HEIGHT,
    };
    let rows = people(window, chat, cx).when(window.poll, |rows| {
        rows.pt(px(metrics::POLL_VOTERS_LIST_TOP))
            .pr(px(metrics::POLL_VOTERS_LIST_END))
    });
    let bar = match window.poll {
        true => Scrollbar::AutoFade,
        false => Scrollbar::default(),
    };
    let list = Scroller::new("reactions-list")
        .bar(bar)
        .track(scroll)
        .h(px(height))
        .child(rows);
    div()
        .flex_1()
        .when(window.poll, |column| {
            column.mt(px(-metrics::POLL_VOTERS_RULE_GAP))
        })
        .on_scroll_wheel(cx.listener(|_, _: &ScrollWheelEvent, _, cx| cx.notify()))
        .child(list)
}

pub(super) fn body(
    window: &ReactionsWindow,
    scroll: &ScrollHandle,
    session: &Entity<Session>,
    chat: &ChatContext,
    cx: &Context<'_, Host<Reactions>>,
) -> Div {
    let row = div().flex();
    let row = match window.poll {
        true => row
            .gap(px(metrics::SPACE_LG))
            .mx(px(-metrics::SPACE_LG))
            .pl(px(metrics::SPACE_LG))
            .mb(px(-metrics::POLL_VOTERS_BLEED))
            .pt(px(metrics::POLL_VOTERS_RULE_GAP))
            .border_t_1()
            .border_color(border_wash_color(BORDER_WASH, cx))
            .child(answers(window, session, chat, cx).into_any_element()),
        false => row
            .gap(px(metrics::REACTIONS_GAP))
            .pt(px(metrics::REACTIONS_TOP))
            .child(tabs(window, session, chat, cx).into_any_element()),
    };
    row.child(list(window, scroll, chat, cx))
}
