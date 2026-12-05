use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::metrics;

use crate::{
    common::*,
    message::{
        parts::{above, hover_time, identity, stack},
        row::Message,
    },
};

const TIME_WIDTH: f32 = 50.0;

pub(crate) fn compact(view: &Message, cx: &App) -> Div {
    let over = above(view, cx).map(|over| div().pl(px(TIME_WIDTH + metrics::SPACE_XS)).child(over));
    let time = hover_time(view, cx).flex_none().w(px(TIME_WIDTH));
    let name = identity(view).flex_none().h(px(metrics::LINE_HEIGHT));
    let line = div()
        .flex()
        .items_start()
        .gap(px(metrics::SPACE_XS))
        .child(time)
        .child(name)
        .child(column().flex_1().children(stack(view, cx)));
    column()
        .w_full()
        .pl(px(metrics::MESSAGE_MARGIN))
        .pr(px(metrics::MESSAGE_END_PADDING))
        .children(over)
        .child(line)
}
