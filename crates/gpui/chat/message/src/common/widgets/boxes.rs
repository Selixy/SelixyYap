use gpui::{App, Div, Styled, div, px};
use selixyyap_core::discord::sender_user;
use selixyyap_gpui_kit::{color, metrics, theme};

pub(crate) fn line() -> Div {
    div().flex().items_center().gap(px(metrics::SPACE_XXS))
}

pub(crate) fn column() -> Div {
    div().flex().flex_col().min_w_0()
}

pub(crate) fn panel(cx: &App) -> Div {
    let theme = theme(cx);
    div()
        .bg(color(theme.raised))
        .border_1()
        .border_color(color(theme.edge))
        .rounded(px(metrics::RADIUS_SM))
}

pub(crate) fn user_of(sender: &str) -> &str {
    sender_user(sender).unwrap_or(sender)
}
