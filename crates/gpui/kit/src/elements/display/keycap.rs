use gpui::{Div, FontWeight, IntoElement, ParentElement, Styled, div, px, rgba};
use selixyyap_theme::theme::Theme;

use crate::{color, metrics};

const FILL: u32 = 0x9797_9f14;

pub fn keycap(theme: &Theme, child: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(metrics::KEYCAP_HEIGHT))
        .pt(px(metrics::KEYCAP_PAD_TOP))
        .pb(px(metrics::KEYCAP_PAD_BOTTOM))
        .px(px(metrics::KEYCAP_PAD_X))
        .rounded(px(metrics::RADIUS_XS))
        .border_1()
        .border_color(color(theme.line))
        .bg(rgba(FILL))
        .text_size(px(metrics::KEYCAP_TEXT_SIZE))
        .line_height(px(metrics::KEYCAP_LINE_HEIGHT))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(theme.text))
        .child(child)
}
