use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, div, px};
use selixyyap_chat::ChatContext;
use selixyyap_gpui_kit::{Glyph, Icon, metrics, rgb_color};

use super::{Square, square};
use crate::rail::model::Preview;

pub(crate) const FOLDER_SIDE: f32 = 48.0;
pub(crate) const FOLDER_RADIUS: f32 = 16.0;
const OPEN_RADIUS: f32 = 12.0;
const MINI_SIDE: f32 = 18.0;
const MINI_GAP: f32 = 4.0;
const CLOSED_ALPHA: f32 = 0.2;
const OPEN_ALPHA: f32 = 0.12;

pub(crate) fn folder_face(
    open: bool,
    tint: u32,
    preview: &[Preview],
    chat: &ChatContext,
    cx: &App,
) -> AnyElement {
    let tint = rgb_color(tint);
    let side = if open {
        metrics::RAIL_ICON
    } else {
        FOLDER_SIDE
    };
    let face = div()
        .size(px(side))
        .flex()
        .flex_wrap()
        .gap(px(MINI_GAP))
        .p(px(MINI_GAP))
        .rounded(px(if open { OPEN_RADIUS } else { FOLDER_RADIUS }));
    if open {
        return face
            .items_center()
            .justify_center()
            .content_center()
            .bg(tint.opacity(OPEN_ALPHA))
            .child(Glyph::new(Icon::Folder).color(tint))
            .into_any_element();
    }
    face.items_start()
        .content_start()
        .bg(tint.opacity(CLOSED_ALPHA))
        .children(preview.iter().take(4).map(|server| {
            square(
                Square {
                    icon: server.icon.as_deref(),
                    letters: server.name.clone(),
                    side: MINI_SIDE,
                    radius: metrics::RADIUS_SM,
                    selected: false,
                },
                chat,
                cx,
            )
        }))
        .into_any_element()
}
