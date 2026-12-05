use gpui::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::{
    chat::ChatMessage,
    clock,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::answer::{Tally, answer};
use crate::common::*;

fn footer(closed: bool, total: usize, cx: &App) -> Div {
    let votes = i18n::trn("{n} vote", "{n} votes", total);
    let ended = closed.then(|| tr("polls.u_00b7_poll_closed"));
    line()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .text_color(color(theme(cx).secondary))
        .child(votes)
        .children(ended)
}

pub(crate) fn poll(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Option<AnyElement> {
    let poll = message.poll.as_ref()?;
    let closed = poll.closed(clock::now_ms() / 1000);
    let tally = Tally {
        total: poll.answers.iter().map(|answer| answer.votes).sum(),
        shown: closed || poll.voted(),
        open: !closed,
        multiselect: poll.multiselect,
    };
    let prompt = (!closed).then(|| {
        let words = if poll.multiselect {
            tr("polls.select_one_or_more_answers")
        } else {
            tr("polls.select_one_answer")
        };
        div()
            .text_size(px(metrics::TIME_TEXT_SIZE))
            .text_color(color(theme(cx).muted))
            .child(words)
    });
    let answers = poll
        .answers
        .iter()
        .map(|found| answer(message, ctx, found, &tally, cx));
    let card = panel(cx)
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .w_full()
        .p(px(metrics::SPACE_MD))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(poll.question.clone()),
        )
        .children(prompt)
        .children(answers)
        .child(footer(closed, tally.total, cx));
    let wide = div()
        .w_full()
        .max_w(px(BLOCK_WIDTH))
        .py(px(ROW_PADDING))
        .child(card);
    Some(wide.into_any_element())
}
