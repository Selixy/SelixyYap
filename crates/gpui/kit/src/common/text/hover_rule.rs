use gpui::{Div, Hsla, InteractiveElement, Styled, div, px};

use crate::metrics;

pub fn hover_rule(group: &'static str, fill: Hsla) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(metrics::BORDER))
        .bg(fill)
        .invisible()
        .group_hover(group, |hovered| hovered.visible())
}
