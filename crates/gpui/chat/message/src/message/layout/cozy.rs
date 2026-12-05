use gpui::{App, Div, InteractiveElement, ParentElement, SharedString, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use crate::{
    common::*,
    message::{
        parts::{ABOVE_HEIGHT, above, header, hover_time, portrait, stack},
        row::{Message, starts},
    },
};

const AVATAR_LIFT: f32 = 2.0;

pub(crate) fn cozy(view: &Message, group: &SharedString, cx: &App) -> Div {
    let starts = starts(view);
    let over = above(view, cx);
    let top = if over.is_some() {
        ABOVE_HEIGHT + AVATAR_LIFT
    } else {
        AVATAR_LIFT
    };
    let mut content = column().w_full().children(over);
    if starts {
        content = content.child(header(view, cx));
    }
    let row = div()
        .relative()
        .w_full()
        .pl(px(metrics::MESSAGE_CONTENT_LEFT))
        .pr(px(metrics::MESSAGE_END_PADDING))
        .child(content.children(stack(view, cx)));
    if starts {
        let row = row.min_h(px(metrics::AVATAR + 2.0 * AVATAR_LIFT));
        let avatar = div()
            .absolute()
            .top(px(top))
            .left(px(metrics::MESSAGE_MARGIN))
            .child(portrait(view));
        row.child(avatar)
    } else {
        let time = hover_time(view, cx)
            .absolute()
            .top_0()
            .left_0()
            .w(px(metrics::MESSAGE_CONTENT_LEFT - metrics::SPACE_XS))
            .invisible()
            .group_hover(group.clone(), |style| style.visible());
        row.child(time)
    }
}
