use gpui::{
    AnyElement, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use selixyyap_core::chat::ServerPicture;
use selixyyap_gpui_kit::{
    BOOST_INK, Glyph, Icon, UPLOAD_BADGE_INK, locked_upload_color, metrics, rgb_color,
};

use crate::common::Ui;

fn badge() -> AnyElement {
    div()
        .absolute()
        .top(px(metrics::SPACE_MD))
        .right(px(metrics::SPACE_MD))
        .flex()
        .items_center()
        .justify_center()
        .size(px(metrics::UPLOAD_BADGE))
        .rounded_full()
        .bg(rgb_color(BOOST_INK))
        .opacity(metrics::UPLOAD_BADGE_OPACITY)
        .child(
            Glyph::new(Icon::Image)
                .size(metrics::UPLOAD_BADGE_ICON)
                .color(rgb_color(UPLOAD_BADGE_INK)),
        )
        .into_any_element()
}

pub(super) fn locked(
    ui: Ui<'_>,
    kind: ServerPicture,
    (width, height, radius): (f32, f32, f32),
) -> AnyElement {
    let open = ui.handle.act(move |screen, _, cx| {
        screen.local.perks = Some(kind);
        cx.notify();
    });
    div()
        .id(("boost-locked", kind as usize))
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(radius))
        .bg(locked_upload_color())
        .cursor_pointer()
        .on_click(open)
        .child(badge())
        .into_any_element()
}
