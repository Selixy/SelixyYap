use gpui::{App, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use selixyyap_chat_core::{ChatContext, ChatEvent, Surface};
use selixyyap_core::{
    chat::Poll,
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{Button, ButtonKind, ButtonSize, color, metrics, theme};

use crate::common::*;

const DAY: u64 = 86_400;
const HOUR: u64 = 3_600;
const MINUTE: u64 = 60;

fn time_left(poll: &Poll, now: u64) -> String {
    let left = poll.expiry.unwrap_or(now).saturating_sub(now);
    let (count, key) = if left >= DAY {
        (left / DAY, "polls.d_left")
    } else if left >= HOUR {
        (left / HOUR, "polls.h_left")
    } else if left >= MINUTE {
        (left / MINUTE, "polls.m_left")
    } else {
        return tr("polls.1m_left").to_owned();
    };
    tr(key).replace("{}", &count.to_string())
}

fn remove(item: &str, ctx: &ChatContext) -> Button {
    let button = Button::new("remove-vote", tr("polls.remove_vote"))
        .kind(ButtonKind::Secondary)
        .size(ButtonSize::Sm);
    if ctx.surface == Surface::Preview {
        return button;
    }
    let ctx = ctx.clone();
    let event = ChatEvent::Unvote(item.to_owned());
    button.on_click(move |_, window, cx| {
        cx.stop_propagation();
        ctx.emit(&event, window, cx);
    })
}

pub(super) fn footer(
    poll: &Poll,
    item: &str,
    ctx: &ChatContext,
    total: usize,
    now: u64,
    cx: &App,
) -> Div {
    let theme = theme(cx);
    let closed = poll.closed(now);
    let state = if closed {
        tr("polls.poll_closed").to_owned()
    } else {
        time_left(poll, now)
    };
    let details = line()
        .gap_0()
        .flex_1()
        .whitespace_nowrap()
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .text_color(color(theme.muted))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.text))
                .child(i18n::trn("{n} vote", "{n} votes", total)),
        )
        .child(div().mx(px(metrics::SPACE_XS)).child("\u{2219}"))
        .child(state);
    line()
        .w_full()
        .flex_wrap()
        .gap(px(metrics::SPACE_MD))
        .min_h(px(metrics::POLL_FOOTER_HEIGHT))
        .child(details)
        .when(!closed && poll.voted(), |row| row.child(remove(item, ctx)))
}
