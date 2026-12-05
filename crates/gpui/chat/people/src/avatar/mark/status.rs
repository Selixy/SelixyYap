use gpui::{Div, Hsla, ParentElement, Styled, div, px};
use selixyyap_core::chat::Presence;
use selixyyap_gpui_kit::{Theme, rgb_color};
use selixyyap_look::{DotFrame, DotInk, DotPart, dot_color, dot_frame, dot_metrics, dot_shape};

use super::frame::{block, place};
use crate::Status;

fn fill(ink: DotInk, ground: Hsla, colors: Theme) -> Hsla {
    dot_color(ink, colors.dark).map_or(ground, rgb_color)
}

fn drawn(part: DotPart, ground: Hsla, colors: Theme) -> Div {
    let frame = DotFrame {
        left: part.left,
        top: part.top,
        width: part.width,
        height: part.height,
    };
    block(frame, part.radius, fill(part.ink, ground, colors))
}

pub(crate) fn status_mark(status: Status, avatar: f32, ground: Hsla, colors: Theme) -> Div {
    let presence = Presence::from(status);
    let parts = dot_shape(presence, avatar as u32);
    place(dot_frame(avatar, Some(presence)))
        .children(parts.into_iter().map(|part| drawn(part, ground, colors)))
}

pub fn presence_glyph(presence: Presence, avatar: f32, ground: Hsla, colors: Theme) -> Div {
    let (side, stroke, _) = dot_metrics(avatar as u32);
    let inset = stroke as f32;
    let parts = dot_shape(presence, avatar as u32).into_iter().skip(1).map(|part| {
        let moved = DotPart {
            left: part.left - inset,
            top: part.top - inset,
            ..part
        };
        drawn(moved, ground, colors)
    });
    div().relative().size(px(side as f32)).children(parts)
}
