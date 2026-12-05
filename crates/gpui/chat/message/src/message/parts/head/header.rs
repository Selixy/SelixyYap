use gpui::{App, Div, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::{metrics, selection_color};

use super::{badges, name, sent};
use crate::{common::*, message::row::Message};

pub(crate) fn identity(view: &Message) -> Div {
    line().child(name(view)).children(badges(view))
}

pub(crate) fn header(view: &Message, cx: &App) -> Div {
    let row = identity(view)
        .gap(px(metrics::SPACE_XS))
        .h(px(metrics::LINE_HEIGHT))
        .child(sent(view, cx));
    if view.ctx.heading_selected() {
        div().flex().child(row.bg(selection_color(cx)))
    } else {
        row
    }
}
