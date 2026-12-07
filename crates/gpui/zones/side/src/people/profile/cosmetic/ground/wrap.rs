use gpui::{
    App, Div, ParentElement, Styled, black, div, linear_color_stop, linear_gradient, px, white,
};
use selixyyap_core::chat::Profile;
use selixyyap_gpui_kit::{color, metrics, rgb_color, theme};

use super::scope::light;

fn ground([top, bottom]: [u32; 2], footer: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .h(px(metrics::PROFILE_BANNER_HEIGHT))
                .bg(rgb_color(top)),
        )
        .child(div().flex_1().bg(linear_gradient(
            180.,
            linear_color_stop(rgb_color(top), 0.),
            linear_color_stop(rgb_color(bottom), 1.),
        )))
        .child(div().flex_none().h(px(footer)).bg(rgb_color(bottom)))
}

fn wrapped(
    profile: &Profile,
    inner: Div,
    (light, footer, edge): (bool, f32, f32),
    cx: &App,
) -> Div {
    let Some(colours) = profile.theme else {
        return div()
            .flex()
            .flex_col()
            .rounded(px(metrics::RADIUS_SM))
            .overflow_hidden()
            .bg(color(theme(cx).raised))
            .child(inner);
    };
    let veil = if light { white() } else { black() };
    let tint = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .rounded(px(metrics::PROFILE_INNER_RADIUS))
        .overflow_hidden()
        .bg(veil.opacity(metrics::PROFILE_THEME_DIM))
        .child(inner);
    div()
        .relative()
        .flex()
        .flex_col()
        .p(px(edge))
        .rounded(px(metrics::RADIUS_SM))
        .overflow_hidden()
        .child(ground(colours, footer))
        .child(tint)
}

pub fn wrap(profile: &Profile, inner: Div, cx: &App) -> Div {
    wrapped(
        profile,
        inner,
        (
            false,
            metrics::PROFILE_SIDEBAR_FOOTER,
            metrics::PROFILE_THEME_EDGE,
        ),
        cx,
    )
}

pub fn popout_wrap(profile: &Profile, inner: Div, cx: &App) -> Div {
    let edge = metrics::PROFILE_THEME_EDGE;
    wrapped(profile, inner, (light(profile), 0., edge), cx)
}

pub fn modal_wrap(profile: &Profile, inner: Div, cx: &App) -> Div {
    wrapped(profile, inner, (light(profile), 0., 0.), cx)
}
