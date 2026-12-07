use gpui::{App, Div, ParentElement, Styled, div, prelude::FluentBuilder, px};
use selixyyap_chat_core::PollStage;
use selixyyap_core::chat::PollAnswer;
use selixyyap_gpui_kit::{
    Glyph, Icon, color, metrics, poll_check_colors, poll_selected_color, theme,
};

use super::super::view::View;

fn voted_check(view: &View<'_>, found: &PollAnswer, cx: &App) -> Div {
    let (ring, tick) = poll_check_colors(view.stage == PollStage::Closed, view.victor(found), cx);
    let under = div()
        .absolute()
        .top(px(metrics::BORDER_STRONG))
        .left(px(metrics::BORDER_STRONG))
        .size(px(metrics::POLL_CHECK_DOT))
        .rounded_full()
        .bg(tick);
    div()
        .relative()
        .flex_none()
        .size(px(metrics::ICON))
        .child(under)
        .child(
            Glyph::new(Icon::CircleCheckFilled)
                .size(metrics::ICON)
                .color(ring),
        )
}

fn radio(selected: bool, cx: &App) -> Div {
    let dot = div()
        .size(px(metrics::POLL_RADIO_DOT))
        .rounded_full()
        .bg(poll_selected_color(cx));
    let ring = div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::POLL_RADIO_RING))
        .rounded_full()
        .border_2()
        .border_color(color(theme(cx).text))
        .when(selected, |ring| ring.child(dot));
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::ICON))
        .child(ring)
}

fn checkbox(selected: bool, cx: &App) -> Div {
    let theme = theme(cx);
    let square = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::POLL_CHECKBOX))
        .rounded(px(metrics::POLL_CHECKBOX_RADIUS));
    if selected {
        square.bg(color(theme.accent)).child(
            Glyph::new(Icon::Check)
                .size(metrics::POLL_CHECKBOX_TICK)
                .color(color(theme.on_accent)),
        )
    } else {
        square.border_2().border_color(color(theme.text))
    }
}

pub(super) fn mark(view: &View<'_>, found: &PollAnswer, cx: &App) -> Option<Div> {
    if view.stage.counts_shown() {
        let mine = found.mine && view.stage != PollStage::Peeking;
        return mine.then(|| voted_check(view, found, cx).relative());
    }
    if !view.interactive {
        return None;
    }
    let selected = view.pick.selected.contains(&found.id);
    Some(if view.poll.multiselect {
        checkbox(selected, cx)
    } else {
        radio(selected, cx)
    })
}
