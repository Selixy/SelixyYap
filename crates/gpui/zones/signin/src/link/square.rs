use std::rc::Rc;

use gpui::{Div, IntoElement, ParentElement, Styled, div, px};
use selixyyap_gpui_kit::{Glyph, Icon, QR_DARK, QR_LIGHT, Qr, auth_box, metrics, rgb_color};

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
            .border_color(rgb_color(QR_LIGHT))
            .bg(rgb_color(QR_DARK))
            .child(
                Glyph::new(Icon::Discord)
                    .size(metrics::ICON)
                    .color(rgb_color(QR_LIGHT)),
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
        .bg(rgb_color(QR_LIGHT))
        .children(code.map(|code| {
            code.picture(auth_box::QR_BOX - 2.0 * auth_box::QR_INSET)
                .into_any_element()
        }))
        .children(logo)
}
