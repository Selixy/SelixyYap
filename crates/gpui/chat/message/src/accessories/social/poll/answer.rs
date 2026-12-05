use gpui::{
    AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px, relative,
};
use selixyyap_chat_core::{ChatContext, ChatEvent};
use selixyyap_core::chat::{ChatMessage, PollAnswer};
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use crate::common::*;

const ANSWER_HEIGHT: f32 = 40.0;
const EMOJI: f32 = 20.0;

pub(super) struct Tally {
    pub(super) total: usize,
    pub(super) shown: bool,
    pub(super) open: bool,
    pub(super) multiselect: bool,
}

impl Tally {
    fn share(&self, answer: &PollAnswer) -> f32 {
        answer.votes as f32 / self.total.max(1) as f32
    }
}

fn mark(tally: &Tally, cx: &App) -> Div {
    let round = if tally.multiselect {
        metrics::RADIUS_XS
    } else {
        metrics::ICON_SMALL
    };
    div()
        .size(px(metrics::ICON_SMALL))
        .rounded(px(round))
        .border_2()
        .border_color(color(theme(cx).muted))
}

fn end(found: &PollAnswer, tally: &Tally, cx: &App) -> Div {
    if !tally.shown {
        return mark(tally, cx);
    }
    let theme = theme(cx);
    let check = Glyph::new(Icon::Check).size(metrics::ICON_SMALL);
    line()
        .gap(px(metrics::SPACE_XS))
        .children(found.mine.then(|| check.color(color(theme.accent))))
        .child(
            div()
                .text_color(color(theme.secondary))
                .child(found.votes.to_string()),
        )
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .child(format!("{:.0}%", tally.share(found) * 100.0)),
        )
}

pub(super) fn answer(
    message: &ChatMessage,
    ctx: &ChatContext,
    found: &PollAnswer,
    tally: &Tally,
    cx: &App,
) -> AnyElement {
    let theme = theme(cx);
    let fill = tally.shown.then(|| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(relative(tally.share(found)))
            .bg(color(theme.accent_soft))
    });
    let picture = found
        .emoji
        .as_ref()
        .map(|key| emoji(ctx, message, key, EMOJI));
    let words = line()
        .relative()
        .w_full()
        .min_h(px(ANSWER_HEIGHT))
        .px(px(metrics::SPACE_XS))
        .gap(px(metrics::SPACE_XS))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .children(picture)
        .child(div().flex_1().min_w_0().child(found.text.clone()))
        .child(end(found, tally, cx));
    let face = div()
        .relative()
        .overflow_hidden()
        .w_full()
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme.field))
        .children(fill)
        .child(words);
    if !tally.open {
        return face.into_any_element();
    }
    let event = ChatEvent::Vote {
        item: message.item.clone(),
        answer: found.id,
    };
    pressable(("answer", found.id), ctx, event)
        .w_full()
        .child(face)
        .into_any_element()
}
