use std::sync::Arc;

use gpui::{
    AnyElement, Div, IntoElement, ParentElement, RenderImage, Styled, div, img, px, relative,
};
use selixyyap_core::chat::Profile;
use selixyyap_profile::{
    FrameAnchor, FrameKind, FrameSlot, frame_shift, frame_side, frame_slots, layer_height,
    staple_foot, staple_top,
};

use crate::people::profile::SheetLook;

struct Art {
    across: f32,
    height: f32,
    shift: f32,
    room: f32,
}

fn laid(base: Div, slot: FrameSlot<'_>, art: &Art) -> Div {
    match (slot.kind, slot.anchor) {
        (FrameKind::Border, _) => base.top_0(),
        (FrameKind::Staple, FrameAnchor::Top) => {
            base.top(px(staple_top(art.across, art.shift, art.height)))
        }
        (FrameKind::Staple, FrameAnchor::Bottom) => {
            base.bottom(px(staple_foot(art.across) - art.height))
        }
        (_, FrameAnchor::Center) => base.top(relative(0.5)).mt(px(-art.height / 2.)),
        (FrameKind::Rail, FrameAnchor::Top) => base.top_0(),
        (FrameKind::Rail, FrameAnchor::Bottom) => base.bottom_0(),
    }
}

fn layer(slot: FrameSlot<'_>, image: &Arc<RenderImage>, side: f32, art: &Art) -> AnyElement {
    let copy = || {
        img(Arc::clone(image))
            .w(px(art.across))
            .h(px(art.height))
            .flex_none()
    };
    let base = div().absolute().left(px(-side)).w(px(art.across));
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
    let Some(frame) = look.cosmetics.frame(Some(&profile.frame)) else {
        return (back, front);
    };
    let side = frame_side(large);
    let across = width + 2. * side;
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
            shift: frame_shift(large),
            room,
        };
        let drawn = layer(slot, &image, side, &art);
        if slot.front {
            front.push(drawn);
        } else {
            back.push(drawn);
        }
    }
    (back, front)
}

pub fn framed(
    look: &SheetLook,
    profile: &Profile,
    card: Div,
    width: f32,
    room: f32,
) -> Div {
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
