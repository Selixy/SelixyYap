use gpui::{AnyElement, App, Div, FontWeight, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat_core::{ChatContext, PollStage};
use selixyyap_core::{chat::ChatMessage, clock, i18n::tr};
use selixyyap_gpui_kit::{color, metrics, theme};

use super::{answer::answer, footer::footer, view::View};
use crate::common::*;

fn header(view: &View<'_>, cx: &App) -> Div {
    let theme = theme(cx);
    let prompt = (view.interactive && view.stage != PollStage::Closed).then(|| {
        let words = if view.poll.multiselect {
            tr("polls.select_one_or_more_answers")
        } else {
            tr("polls.select_one_answer")
        };
        div()
            .mt(px(metrics::SPACE_XXS))
            .text_size(px(metrics::SMALL_TEXT_SIZE))
            .line_height(px(metrics::SMALL_LINE_HEIGHT))
            .text_color(color(theme.muted))
            .child(words)
    });
    div()
        .flex()
        .flex_col()
        .pr(px(metrics::ICON + metrics::SPACE_XS))
        .child(
            div()
                .text_size(px(metrics::TEXT_SIZE))
                .line_height(px(metrics::NAV_LINE_HEIGHT))
                .font_weight(FontWeight::MEDIUM)
                .text_color(color(theme.text))
                .child(view.poll.question.clone()),
        )
        .children(prompt)
}

pub(crate) fn poll(message: &ChatMessage, ctx: &ChatContext, cx: &App) -> Option<AnyElement> {
    let poll = message.poll.as_ref()?;
    let view = View::of(message, ctx, poll, clock::now_ms() / 1000);
    let answers = div()
        .flex()
        .flex_col()
        .gap(px(metrics::SPACE_XS))
        .mt(px(metrics::SPACE_XS))
        .mb(px(metrics::SPACE_MD))
        .children(poll.answers.iter().map(|found| answer(&view, found, cx)));
    let card = panel(cx)
        .flex()
        .flex_col()
        .w_full()
        .min_w(px(metrics::POLL_MIN_WIDTH))
        .max_w(px(metrics::POLL_MAX_WIDTH))
        .p(px(metrics::SPACE_MD))
        .child(header(&view, cx))
        .child(answers)
        .child(footer(&view, cx));
    let wide = div().w_full().py(px(ROW_PADDING)).child(card);
    Some(wide.into_any_element())
}
