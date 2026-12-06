use gpui::{
    AnchoredPositionMode, AnyElement, App, BoxShadow, Corner, Div, FontWeight, IntoElement,
    ParentElement, Styled, anchored, deferred, div, point, px, white,
};

use crate::{color, floating_shadow, metrics, theme};

pub fn rich_bubble(cx: &App) -> Div {
    let theme = theme(cx);
    let mut shadow = floating_shadow();
    shadow.push(BoxShadow {
        color: white().opacity(metrics::RICH_TOOLTIP_RING_ALPHA),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
    });
    div()
        .flex_none()
        .max_w(px(metrics::RICH_TOOLTIP_MAX_WIDTH))
        .p(px(metrics::RICH_TOOLTIP_PADDING))
        .rounded(px(metrics::RADIUS_XS))
        .bg(color(theme.tooltip))
        .text_color(color(theme.text))
        .text_size(px(metrics::SMALL_TEXT_SIZE))
        .line_height(px(metrics::SMALL_LINE_HEIGHT))
        .font_weight(FontWeight::NORMAL)
        .shadow(shadow)
}

pub fn place_above(bubble: impl IntoElement, gap: f32) -> impl IntoElement {
    let placed = anchored()
        .position_mode(AnchoredPositionMode::Local)
        .anchor(Corner::BottomLeft)
        .offset(point(px(0.), px(-gap)))
        .child(bubble);
    div()
        .absolute()
        .top_0()
        .left_0()
        .w_full()
        .h_0()
        .flex()
        .justify_center()
        .child(deferred(placed))
}

pub fn above_tip(content: AnyElement, cx: &App) -> impl IntoElement + use<> {
    place_above(rich_bubble(cx).child(content), metrics::RICH_TOOLTIP_GAP)
}
