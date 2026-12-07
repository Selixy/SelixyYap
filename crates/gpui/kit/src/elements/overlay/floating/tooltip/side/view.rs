use gpui::{
    AnyElement, App, Corner, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    anchored, deferred, div, point, px,
};

use super::caret::caret;
use crate::{color, metrics, popout_shadow, theme};

pub struct SideTip {
    pub label: SharedString,
    pub rows: Vec<AnyElement>,
    pub left: f32,
    pub middle: f32,
}

fn bubble(label: SharedString, rows: Vec<AnyElement>, cx: &App) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let ground = color(theme.tooltip);
    let ring = color(theme.muted).opacity(metrics::TOOLTIP_RING_ALPHA);
    let body = div()
        .max_w(px(metrics::SIDE_TOOLTIP_MAX_WIDTH))
        .px(px(metrics::SPACE_SM - metrics::BORDER))
        .py(px(metrics::SPACE_XS - metrics::BORDER))
        .rounded(px(metrics::RADIUS_SM))
        .bg(ground)
        .border_1()
        .border_color(ring)
        .shadow(vec![popout_shadow()])
        .text_color(color(theme.text))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::SIDE_TOOLTIP_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .child(div().line_clamp(metrics::SIDE_TOOLTIP_LINES).child(label))
        .children(rows);
    let pointer = div()
        .absolute()
        .top(px(metrics::SIDE_TOOLTIP_CARET_DROP))
        .bottom_0()
        .left(px(-metrics::SIDE_TOOLTIP_CARET_REACH))
        .flex()
        .items_center()
        .child(caret(ground, ring));
    div().relative().flex_none().child(body).child(pointer)
}

pub fn side_tip(tip: SideTip, cx: &App) -> impl IntoElement + use<> {
    let centred = div()
        .flex()
        .items_center()
        .h_0()
        .child(bubble(tip.label, tip.rows, cx));
    let placed = anchored()
        .anchor(Corner::TopLeft)
        .offset(point(px(tip.left), px(tip.middle)))
        .child(centred);
    div().absolute().top_0().left_0().child(deferred(placed))
}
