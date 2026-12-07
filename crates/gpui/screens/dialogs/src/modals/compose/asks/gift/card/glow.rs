use gpui::{
    App, Div, FontWeight, Hsla, ParentElement, Styled, div, linear_color_stop, linear_gradient, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{
    GIFT_GLOW_BLUE, GIFT_GLOW_PINK, GIFT_PILL_BLUE, GIFT_PILL_PINK, border_subtle, color, metrics,
    rgb_color, theme,
};

fn layer(angle: f32, from: Hsla, to: Hsla, end: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(metrics::RADIUS_SM))
        .bg(linear_gradient(
            angle,
            linear_color_stop(from, 0.0),
            linear_color_stop(to, end),
        ))
}

pub(super) fn glow(cx: &App) -> [Div; 2] {
    let ground = color(theme(cx).raised);
    let tint = |rgb| rgb_color(rgb).opacity(metrics::GIFT_GLOW_ALPHA);
    [
        layer(90.0, tint(GIFT_GLOW_PINK), tint(GIFT_GLOW_BLUE), 1.0),
        layer(180.0, ground.opacity(0.0), ground, metrics::GIFT_GLOW_END),
    ]
}

pub(super) fn pill(cx: &App) -> Div {
    let ground = color(theme(cx).chat);
    let tint = |rgb| ground.blend(rgb_color(rgb).opacity(metrics::GIFT_PILL_ALPHA));
    let body = div()
        .flex()
        .items_center()
        .h(px(metrics::GIFT_PILL_HEIGHT))
        .px(px(metrics::SPACE_MD))
        .rounded(px(metrics::GIFT_PILL_RADIUS))
        .border_1()
        .border_color(color(border_subtle(cx)))
        .bg(linear_gradient(
            90.0,
            linear_color_stop(tint(GIFT_PILL_PINK), 0.0),
            linear_color_stop(tint(GIFT_PILL_BLUE), 1.0),
        ))
        .text_size(px(metrics::GIFT_PILL_TEXT_SIZE))
        .font_weight(FontWeight::SEMIBOLD)
        .child(tr("gift_shop.trial_activated").to_uppercase());
    div()
        .absolute()
        .top(px(metrics::GIFT_PILL_TOP))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(body)
}
