use gpui::{
    App, Corner, FontWeight, IntoElement, ParentElement, SharedString, Styled,
    anchored, deferred, div, point, px,
};

use crate::{color, floating_shadow, metrics, theme};

pub struct SideTip {
    pub label: SharedString,
    pub left: f32,
    pub middle: f32,
}

pub fn side_tip(tip: SideTip, cx: &App) -> impl IntoElement + use<> {
    let theme = theme(cx);
    let bubble = div()
        .flex_none()
        .max_w(px(metrics::SIDE_TOOLTIP_MAX_WIDTH))
        .px(px(metrics::SPACE_SM))
        .py(px(metrics::SPACE_XS))
        .rounded(px(metrics::RADIUS_SM))
        .bg(color(theme.raised))
        .text_color(color(theme.text))
        .text_size(px(metrics::TEXT_SIZE))
        .line_height(px(metrics::ICON_MEDIUM))
        .font_weight(FontWeight::SEMIBOLD)
        .shadow(floating_shadow())
        .child(tip.label);
    let centred = div()
        .flex()
        .items_center()
        .h_0()
        .child(bubble);
    deferred(
        anchored()
            .anchor(Corner::TopLeft)
            .offset(point(px(tip.left), px(tip.middle)))
            .child(centred),
    )
}
