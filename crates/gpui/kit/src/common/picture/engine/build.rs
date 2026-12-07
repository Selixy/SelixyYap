use std::sync::Arc;

use gpui::{
    Corners, ElementId, HitboxBehavior, IntoElement, ObjectFit, Pixels, RenderImage, Styled, canvas,
};

use super::draw::{Playback, Shape, draw};
use crate::common::picture::rule::Motion;

fn element(id: ElementId, image: Arc<RenderImage>, shape: Shape) -> impl IntoElement + Styled {
    canvas(
        |bounds, window, _| (bounds, window.insert_hitbox(bounds, HitboxBehavior::Normal)),
        move |_, prepared, window, cx| draw(id, image, shape, prepared, (window, cx)),
    )
    .size_full()
}

pub fn animated(
    id: impl Into<ElementId>,
    motion: Motion,
    image: Arc<RenderImage>,
    fit: ObjectFit,
    corners: Corners<Pixels>,
) -> impl IntoElement + Styled {
    let shape = Shape {
        fit,
        corners,
        playback: Playback::default(),
        motion: Some(motion),
    };
    element(id.into(), image, shape)
}

pub fn animated_with(
    id: impl Into<ElementId>,
    image: Arc<RenderImage>,
    fit: ObjectFit,
    corners: Corners<Pixels>,
    playback: Playback,
) -> impl IntoElement + Styled {
    let shape = Shape {
        fit,
        corners,
        playback,
        motion: None,
    };
    element(id.into(), image, shape)
}
