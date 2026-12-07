use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Styled, div, px, relative,
};
use selixyyap_chat_core::ChatEvent;
use selixyyap_core::chat::PollAnswer;
use selixyyap_gpui_kit::{
    color, ease_in_out_web, metrics, poll_answer_color, poll_fill_color, poll_hover_color,
    poll_outline_color, poll_selected_color, theme,
};

use super::{super::view::View, mark::mark, results::results};
use crate::common::*;

fn fill(view: &View<'_>, found: &PollAnswer, cx: &App) -> Option<AnyElement> {
    if !view.stage.counts_shown() {
        return None;
    }
    let share = view.percent(found) as f32 / 100.0;
    let bar = div()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(relative(share))
        .bg(poll_fill_color(view.ink(found), cx));
    if !view.pick.sent {
        return Some(bar.into_any_element());
    }
    let id = format!("poll-fill-{}-{}", view.message.item, found.id);
    let time = Duration::from_millis(metrics::POLL_FILL_GROWTH_MS);
    let growth = Animation::new(time).with_easing(ease_in_out_web);
    let grown = bar.with_animation(ElementId::Name(id.into()), growth, move |bar, done| {
        bar.w(relative(share * done))
    });
    Some(grown.into_any_element())
}

fn face(view: &View<'_>, found: &PollAnswer, cx: &App) -> Div {
    let picture = found.emoji.as_ref().map(|key| {
        div()
            .relative()
            .flex_none()
            .mr(px(metrics::POLL_EMOJI_GAP))
            .child(emoji(view.ctx, view.message, key, metrics::ICON))
    });
    let outline = if view.pick.selected.contains(&found.id) && !view.stage.counts_shown() {
        Some(poll_selected_color(cx))
    } else {
        poll_outline_color(view.ink(found), cx)
    };
    div()
        .relative()
        .overflow_hidden()
        .flex()
        .items_center()
        .w_full()
        .m(px(-metrics::BORDER))
        .min_h(px(metrics::POLL_ANSWER_HEIGHT + 2.0 * metrics::BORDER))
        .px(px(metrics::POLL_ANSWER_PADDING_X))
        .py(px(metrics::POLL_ANSWER_PADDING_Y))
        .gap(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .border_1()
        .border_color(outline.unwrap_or_default())
        .bg(poll_answer_color())
        .text_color(color(theme(cx).text))
        .font_weight(FontWeight::SEMIBOLD)
        .children(fill(view, found, cx))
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
        .children(results(view, found, cx))
        .children(mark(view, found, cx))
}

pub(in super::super) fn answer(view: &View<'_>, found: &PollAnswer, cx: &App) -> AnyElement {
    let face = face(view, found, cx);
    if view.stage.counts_shown() || !view.interactive {
        return face.into_any_element();
    }
    let event = ChatEvent::PickAnswer {
        item: view.message.item.clone(),
        answer: found.id,
        multiselect: view.poll.multiselect,
    };
    let face = if view.pick.selected.contains(&found.id) {
        face
    } else {
        let hover = poll_hover_color();
        face.hover(move |style| style.border_color(hover))
    };
    pressable(("answer", found.id), view.ctx, event)
        .flex()
        .child(face)
        .into_any_element()
}
