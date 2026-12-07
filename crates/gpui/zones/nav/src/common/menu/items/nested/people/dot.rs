// The round of a role's colour before its name, as Discord's role menu draws it.
use gpui::{Div, ParentElement, Styled, div, px, rgb};
use selixyyap_gpui_kit::metrics;
use selixyyap_server_settings::role_colour;

pub(super) fn role_dot(colour: Option<u32>) -> Div {
    let round = div()
        .size(px(metrics::MENU_ROLE_DOT))
        .rounded_full()
        .bg(rgb(role_colour(colour.unwrap_or(0))));
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(metrics::MENU_ACCESSORY))
        .child(round)
}
