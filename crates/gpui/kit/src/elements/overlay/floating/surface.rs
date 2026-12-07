use gpui::{App, BoxShadow, Div, Styled, black, div, point, px};

use crate::{color, metrics, theme};

const SHADOW_OPACITY: f32 = 0.4;
const SHADOW_DROP: f32 = 8.0;
const SHADOW_BLUR: f32 = 24.0;
const POPOUT_SHADOW_OPACITY: f32 = 0.24;
const POPOUT_SHADOW_DROP: f32 = 12.0;

pub fn floating_shadow() -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: black().opacity(SHADOW_OPACITY),
        offset: point(px(0.), px(SHADOW_DROP)),
        blur_radius: px(SHADOW_BLUR),
        spread_radius: px(0.),
    }]
}

pub fn popout_shadow() -> BoxShadow {
    BoxShadow {
        color: black().opacity(POPOUT_SHADOW_OPACITY),
        offset: point(px(0.), px(POPOUT_SHADOW_DROP)),
        blur_radius: px(SHADOW_BLUR),
        spread_radius: px(0.),
    }
}

pub fn floating_surface(cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .bg(color(theme.raised))
        .text_color(color(theme.text))
        .border_1()
        .border_color(color(theme.edge))
        .rounded(px(metrics::RADIUS_SM))
        .shadow(floating_shadow())
}
