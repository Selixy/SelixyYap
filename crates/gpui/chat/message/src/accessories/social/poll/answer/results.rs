use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_chat_core::ChatEvent;
use selixyyap_core::{
    chat::PollAnswer,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::{
    super::view::View,
    tip::{tip, watched},
};
use crate::common::*;

pub(super) fn results(view: &View<'_>, found: &PollAnswer, cx: &App) -> Option<Div> {
    if !view.stage.counts_shown() {
        return None;
    }
    let event = ChatEvent::ShowVoters {
        item: view.message.item.clone(),
        answer: Some(found.id),
    };
    let words = i18n::trn("{n} vote", "{n} votes", found.votes);
    let votes = div()
        .text_size(px(metrics::TIME_TEXT_SIZE))
        .line_height(px(metrics::TINY_LINE_HEIGHT));
    let votes = if view.interactive {
        let button = pressable(("votes", found.id), view.ctx, event);
        let button = underlined_on_hover(button, words, color(theme(cx).text));
        votes
            .relative()
            .child(watched(button, view, found.id))
            .children(tip(view, found.id, cx))
    } else {
        votes.child(words)
    };
    let percent = view.percent(found).to_string();
    Some(
        line()
            .relative()
            .gap(px(metrics::SPACE_XS))
            .whitespace_nowrap()
            .child(votes)
            .child(
                div()
                    .text_size(px(metrics::TEXT_SIZE))
                    .line_height(px(metrics::NAV_LINE_HEIGHT))
                    .child(tr("polls.percent").replace("{}", &percent)),
            ),
    )
}
