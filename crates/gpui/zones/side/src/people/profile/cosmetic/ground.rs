use gpui::{
    App, Div, ParentElement, Styled, black, div, linear_color_stop, linear_gradient, px, white,
};
use selixyyap_core::chat::Profile;
use selixyyap_gpui_kit::{
    ThemeScope, color, metrics, rgb_color, scoped_theme, standard_light, theme,
};
use selixyyap_profile::light_profile;

fn light(profile: &Profile) -> bool {
    profile.theme.is_some_and(|[primary, _]| light_profile(primary))
}

pub fn profile_scope(profile: &Profile) -> Option<ThemeScope> {
    light(profile).then(|| scoped_theme(standard_light()))
}

fn wrapped(profile: &Profile, inner: Div, light: bool, cx: &App) -> Div {
    let Some([top, bottom]) = profile.theme else {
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
        .flex()
        .flex_col()
        .p(px(metrics::PROFILE_THEME_EDGE))
        .rounded(px(metrics::RADIUS_SM))
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgb_color(top), metrics::PROFILE_THEME_FIRST_STOP),
            linear_color_stop(rgb_color(bottom), 1.),
        ))
        .child(tint)
}

pub fn wrap(profile: &Profile, inner: Div, cx: &App) -> Div {
    wrapped(profile, inner, false, cx)
}

pub fn popout_wrap(profile: &Profile, inner: Div, cx: &App) -> Div {
    wrapped(profile, inner, light(profile), cx)
}

pub fn edge(profile: &Profile) -> f32 {
    if profile.theme.is_some() {
        2. * metrics::PROFILE_THEME_EDGE
    } else {
        0.
    }
}
