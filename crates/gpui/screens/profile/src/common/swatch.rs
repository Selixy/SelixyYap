use gpui::{
    App, Div, ElementId, Hsla, InteractiveElement, ParentElement, Stateful, Styled, div, px,
};
use selixyyap_gpui_kit::{color, metrics, theme};

const SIDE: f32 = 26.;
const RING: f32 = 2.;

pub fn swatch(id: impl Into<ElementId>, fill: Hsla, chosen: bool, cx: &App) -> Stateful<Div> {
    let ink = color(theme(cx).text);
    let ring = if chosen { ink } else { fill };
    div()
        .id(id.into())
        .flex_none()
        .size(px(SIDE))
        .p(px(RING))
        .border_2()
        .border_color(ring)
        .rounded(px(metrics::RADIUS_SM))
        .cursor_pointer()
        .child(div().size_full().rounded(px(metrics::RADIUS_XS)).bg(fill))
}
