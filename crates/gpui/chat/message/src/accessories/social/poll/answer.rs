use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div,
    prelude::FluentBuilder, px, relative,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::{
    chat::{ChatMessage, PollAnswer},
    i18n::{self, tr},
};
use selixyyap_gpui_kit::{
    Glyph, Icon, PollInk, color, metrics, poll_answer_color, poll_fill_color, poll_outline_color,
    theme,
};

use crate::common::*;

pub(super) struct Tally {
    pub(super) total: usize,
    pub(super) top: usize,
    pub(super) shown: bool,
    pub(super) open: bool,
    pub(super) multiselect: bool,
}

impl Tally {
    fn share(&self, answer: &PollAnswer) -> f32 {
        answer.votes as f32 / self.total.max(1) as f32
    }

    fn ink(&self, answer: &PollAnswer) -> PollInk {
        if !self.open && self.top > 0 && answer.votes == self.top {
            PollInk::Victor
        } else if answer.mine {
            PollInk::Voted
        } else {
            PollInk::Normal
        }
    }
}

fn mark(tally: &Tally, cx: &App) -> Div {
    let theme = theme(cx);
    if tally.shown {
        let dot = div()
            .absolute()
            .top(px(metrics::BORDER_STRONG))
            .left(px(metrics::BORDER_STRONG))
            .size(px(metrics::POLL_CHECK_DOT))
            .rounded_full()
            .bg(color(theme.on_accent));
        let check = Glyph::new(Icon::CircleCheckFilled)
            .size(metrics::ICON)
            .color(color(theme.accent));
        return div()
            .relative()
            .flex_none()
            .size(px(metrics::ICON))
            .child(dot)
            .child(check);
    }
    let round = if tally.multiselect {
        metrics::RADIUS_XS
    } else {
        metrics::ICON
    };
    div()
        .flex_none()
        .size(px(metrics::ICON))
        .rounded(px(round))
        .border_2()
        .border_color(color(theme.muted))
}

fn shares(found: &PollAnswer, tally: &Tally, cx: &App) -> Div {
    let votes = i18n::trn("{n} vote", "{n} votes", found.votes);
    let percent = (tally.share(found) * 100.0).round() as usize;
    line()
        .relative()
        .gap(px(metrics::SPACE_XS))
        .whitespace_nowrap()
        .child(
            div()
                .text_size(px(metrics::TIME_TEXT_SIZE))
                .line_height(px(metrics::TINY_LINE_HEIGHT))
                .text_color(color(theme(cx).text))
                .child(votes),
        )
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .child(tr("polls.percent").replace("{}", &percent.to_string())),
        )
}

fn face(
    message: &ChatMessage,
    ctx: &ChatContext,
    found: &PollAnswer,
    tally: &Tally,
    cx: &App,
) -> Div {
    let ink = tally.ink(found);
    let fill = tally.shown.then(|| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(relative(tally.share(found)))
            .bg(poll_fill_color(ink, cx))
    });
    let picture = found.emoji.as_ref().map(|key| {
        div()
            .relative()
            .flex_none()
            .mr(px(metrics::POLL_EMOJI_GAP))
            .child(emoji(ctx, message, key, metrics::ICON))
    });
    let outline = poll_outline_color(ink, cx).unwrap_or_default();
    div()
        .relative()
        .overflow_hidden()
        .flex()
        .items_center()
        .m(px(-metrics::BORDER))
        .min_h(px(metrics::POLL_ANSWER_HEIGHT + 2.0 * metrics::BORDER))
        .px(px(metrics::POLL_ANSWER_PADDING_X))
        .py(px(metrics::POLL_ANSWER_PADDING_Y))
        .gap(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(outline)
        .bg(poll_answer_color())
        .text_color(color(theme(cx).text))
        .font_weight(FontWeight::SEMIBOLD)
        .children(fill)
        .children(picture)
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .text_size(px(metrics::SMALL_TEXT_SIZE))
                .line_height(px(metrics::SMALL_LINE_HEIGHT))
                .child(found.text.clone()),
        )
        .when(tally.shown, |face| face.child(shares(found, tally, cx)))
        .when(!tally.shown || found.mine, |face| face.child(mark(tally, cx)))
}

pub(super) fn answer(
    message: &ChatMessage,
    ctx: &ChatContext,
    found: &PollAnswer,
    tally: &Tally,
    cx: &App,
) -> AnyElement {
    let face = face(message, ctx, found, tally, cx);
    if !tally.open || tally.shown {
        return face.into_any_element();
    }
    let event = ChatEvent::Vote {
        item: message.item.clone(),
        answer: found.id,
    };
    pressable(("answer", found.id), ctx, event)
        .flex()
        .child(face)
        .into_any_element()
}
