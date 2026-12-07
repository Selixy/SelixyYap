use std::sync::Arc;

use gpui::{
    AnyElement, Corners, Div, IntoElement, ObjectFit, ParentElement, RenderImage, SharedString,
    Styled, div, px, relative,
};
use selixyyap_core::chat::Profile;
use selixyyap_gpui_kit::{Motion, animated};
use selixyyap_profile::{
    FrameAnchor, FrameKind, FrameOverflow, FrameSlot, frame_overflow, frame_slots, layer_height,
};

use crate::people::profile::SheetLook;

struct Art {
    across: f32,
    height: f32,
    overflow: FrameOverflow,
    room: f32,
}

fn laid(base: Div, slot: FrameSlot<'_>, art: &Art) -> Div {
    match (slot.kind, slot.anchor) {
        (FrameKind::Border, _) => base.top_0(),
        (FrameKind::Staple, FrameAnchor::Top) => base.top(px(-art.overflow.top)),
        (FrameKind::Staple, FrameAnchor::Bottom) => base.bottom(px(-art.overflow.bottom)),
        (_, FrameAnchor::Center) => base.top(relative(0.5)).mt(px(-art.height / 2.)),
        (FrameKind::Rail, FrameAnchor::Top) => base.top_0(),
        (FrameKind::Rail, FrameAnchor::Bottom) => base.bottom_0(),
    }
}

fn layer(slot: FrameSlot<'_>, image: &Arc<RenderImage>, art: &Art) -> AnyElement {
    let copy = || {
        let picture = animated(
            SharedString::from(slot.src.to_owned()),
            Motion::Card,
            Arc::clone(image),
            ObjectFit::Fill,
            Corners::default(),
        );
        div()
            .w(px(art.across))
            .h(px(art.height))
            .flex_none()
            .child(picture)
    };
    let base = div()
        .absolute()
        .left(px(-art.overflow.side))
        .w(px(art.across));
    let base = laid(base, slot, art);
    if slot.kind == FrameKind::Border {
        let copies = (art.room / art.height).ceil() as usize + 1;
        return base
            .h_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .children((0..copies).map(|_| copy()))
            .into_any_element();
    }
    base.h(px(art.height)).child(copy()).into_any_element()
}

pub fn frame_layers(
    look: &SheetLook,
    profile: &Profile,
    width: f32,
    room: f32,
    large: bool,
) -> (Vec<AnyElement>, Vec<AnyElement>) {
    let (mut back, mut front) = (Vec::new(), Vec::new());
    let Some(frame) = look.cosmetics.frame(profile.frame.as_deref()) else {
        return (back, front);
    };
    let overflow = frame_overflow(frame, width);
    let across = width + 2. * overflow.side;
    for slot in frame_slots(frame, large) {
        let Some(image) = look.chat.pictures.get(slot.src) else {
            continue;
        };
        let size = image.size(0);
        let Some(height) = layer_height(across, u32::from(size.width), u32::from(size.height))
        else {
            continue;
        };
        if height <= 0. {
            continue;
        }
        let art = Art {
            across,
            height,
            overflow,
            room,
        };
        let drawn = layer(slot, &image, &art);
        if slot.front {
            front.push(drawn);
        } else {
            back.push(drawn);
        }
    }
    (back, front)
}

pub fn framed(look: &SheetLook, profile: &Profile, card: Div, width: f32, room: f32) -> Div {
    let (back, front) = frame_layers(look, profile, width, room, false);
    if back.is_empty() && front.is_empty() {
        return card;
    }
    div()
        .relative()
        .w(px(width))
        .children(back)
        .child(card)
        .children(front)
}

pub fn inset(look: &SheetLook, profile: &Profile, card: Div, width: f32, room: f32) -> Div {
    let Some(frame) = look.cosmetics.frame(profile.frame.as_deref()) else {
        return card;
    };
    let overflow = frame_overflow(frame, width);
    let (back, front) = frame_layers(look, profile, width, room, false);
    if back.is_empty() && front.is_empty() {
        return card;
    }
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .w(px(width))
        .mt(px(overflow.top))
        .mx(px(overflow.side))
        .mb(px(overflow.bottom))
        .children(back)
        .child(card)
        .children(front)
}
