use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_core::chat::NoticeKind;
use selixyyap_gpui_kit::{Glyph, Icon, color, metrics, theme};

use super::outcome;
use crate::{
    common::*,
    message::{parts::stack, row::Message},
};

fn sign(view: &Message, cx: &App) -> Option<Glyph> {
    let theme = theme(cx);
    let (icon, ink) = match view.message.notice.as_ref()?.kind {
        NoticeKind::Pinned(_) => (Icon::Pin, theme.muted),
        NoticeKind::Joined => (Icon::UserPlus, theme.live),
        NoticeKind::ThreadStarted => (Icon::Thread, theme.muted),
        NoticeKind::Call => (Icon::Phone, theme.live),
        NoticeKind::PollResult(_) => (Icon::ChartBar, theme.muted),
    };
    Some(Glyph::new(icon).size(metrics::ICON_SMALL).color(color(ink)))
}

pub(crate) fn system(view: &Message, cx: &App) -> Div {
    let gutter = div()
        .absolute()
        .top_0()
        .left(px(metrics::MESSAGE_MARGIN))
        .w(px(metrics::AVATAR))
        .h(px(metrics::LINE_HEIGHT))
        .flex()
        .items_center()
        .justify_center()
        .children(sign(view, cx));
    div()
        .relative()
        .w_full()
        .pl(px(metrics::MESSAGE_CONTENT_LEFT))
        .pr(px(metrics::MESSAGE_END_PADDING))
        .child(
            column()
                .w_full()
                .children(stack(view, cx))
                .children(outcome(view, cx)),
        )
        .child(gutter)
}
