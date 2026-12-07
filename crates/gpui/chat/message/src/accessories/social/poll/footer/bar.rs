use gpui::{App, Div, FontWeight, IntoElement, ParentElement, Stateful, Styled, div, px};
use selixyyap_chat_core::{ChatEvent, PollStage};
use selixyyap_core::i18n::{self, tr};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::{super::view::View, actions::action, time::time_left};
use crate::common::*;

fn text_button(
    view: &View<'_>,
    id: &'static str,
    words: String,
    event: ChatEvent,
    cx: &App,
) -> Stateful<Div> {
    let ink = color(theme(cx).text);
    let button = pressable(id, view.ctx, event)
        .font_weight(FontWeight::MEDIUM)
        .text_color(ink);
    underlined_on_hover(button, words, ink)
}

fn foot(cx: &App) -> Div {
    line()
        .w_full()
        .flex_wrap()
        .gap(px(metrics::SPACE_MD))
        .min_h(px(metrics::POLL_FOOTER_HEIGHT))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme(cx).muted))
}

pub(in super::super) fn footer(view: &View<'_>, cx: &App) -> Div {
    let state = if view.stage == PollStage::Closed {
        tr("polls.poll_closed").to_owned()
    } else {
        time_left(view.poll.expiry, view.now)
    };
    let voters = ChatEvent::ShowVoters {
        item: view.message.item.clone(),
        answer: None,
    };
    if !view.interactive && view.stage != PollStage::Closed {
        return foot(cx).child(tr("polls.view_original_message_to_interact"));
    }
    let count = i18n::trn("{n} vote", "{n} votes", view.total);
    let count = if view.interactive {
        text_button(view, "voters", count, voters, cx).into_any_element()
    } else {
        div().child(count).into_any_element()
    };
    let details = line()
        .gap_0()
        .flex_1()
        .whitespace_nowrap()
        .text_color(color(theme(cx).muted))
        .child(count)
        .child(div().mx(px(metrics::SPACE_XS)).child("\u{2219}"))
        .child(state);
    let peek = (view.interactive && view.stage == PollStage::Choosing).then(|| {
        let event = ChatEvent::PeekPoll(view.message.item.clone());
        let words = tr("polls.show_results").to_owned();
        text_button(view, "show-results", words, event, cx)
    });
    foot(cx)
        .child(details)
        .children(peek)
        .children(view.interactive.then(|| action(view)).flatten())
}
