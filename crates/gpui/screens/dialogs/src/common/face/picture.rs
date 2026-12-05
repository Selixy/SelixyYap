use gpui::{AnyElement, App, ElementId, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::{ChatContext, people::Avatar};
use selixyyap_dialogs::Face;
use selixyyap_gpui_kit::{Glyph, Icon, color, theme};
use selixyyap_gpui_nav::server_icon;

const SERVER_RADIUS_SHARE: f32 = 3.0;
const GLYPH_SHARE: f32 = 0.6;

pub(crate) fn face(
    shown: &Face<Icon>,
    id: impl Into<ElementId>,
    name: &str,
    side: f32,
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    match shown {
        Face::Avatar(picture) => Avatar::new(id, name.to_owned(), chat.clone())
            .size(side)
            .picture(picture.as_deref())
            .into_any_element(),
        Face::Server(picture) => server_icon(
            picture.as_deref(),
            name,
            side,
            side / SERVER_RADIUS_SHARE,
            chat,
            cx,
        ),
        Face::Icon(icon) => div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(side))
            .child(
                Glyph::new(*icon)
                    .size(side * GLYPH_SHARE)
                    .color(color(theme(cx).muted)),
            )
            .into_any_element(),
    }
}
