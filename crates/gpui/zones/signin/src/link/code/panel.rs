use std::rc::Rc;

use gpui::{Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::{Glyph, Icon, auth_box, metrics, rgb_color};

use super::qr::{DARK, LIGHT, Qr};

pub(crate) fn square(code: Option<Rc<Qr>>) -> Div {
    let logo = code.is_some().then(|| {
        div()
            .absolute()
            .flex()
            .items_center()
            .justify_center()
            .size(px(auth_box::QR_LOGO))
            .rounded_full()
            .border(px(metrics::BORDER_STRONG * 2.0))
            .border_color(rgb_color(LIGHT))
            .bg(rgb_color(DARK))
            .child(
                Glyph::new(Icon::Discord)
                    .size(metrics::ICON)
                    .color(rgb_color(LIGHT)),
            )
    });
    div()
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(auth_box::QR_BOX))
        .rounded(px(metrics::RADIUS_XS))
        .bg(rgb_color(LIGHT))
        .children(code.map(|code| code.picture().into_any_element()))
        .children(logo)
}
