use std::sync::Arc;

use gpui::{
    Corners, ElementId, HitboxBehavior, IntoElement, ObjectFit, Pixels, RenderImage, Styled,
    canvas,
};

use super::draw::{Play, Playback, Shape, draw};

const FROM_START: Playback = Playback {
    origin: None,
    plays: 0,
};

fn element(
    id: ElementId,
    image: Arc<RenderImage>,
    (fit, corners): (ObjectFit, Corners<Pixels>),
    (playback, play): (Playback, Play),
) -> impl IntoElement + Styled {
    let shape = Shape {
        fit,
        corners,
        playback,
        play,
    };
    canvas(
        |bounds, window, _| (bounds, window.insert_hitbox(bounds, HitboxBehavior::Normal)),
        move |_, prepared, window, cx| draw(id, image, shape, prepared, (window, cx)),
    )
    .size_full()
}

pub fn moving(
    id: impl Into<ElementId>,
    image: Arc<RenderImage>,
    fit: ObjectFit,
    corners: Corners<Pixels>,
) -> impl IntoElement + Styled {
    moving_with(id, image, fit, corners, FROM_START)
}

pub fn moving_with(
    id: impl Into<ElementId>,
    image: Arc<RenderImage>,
    fit: ObjectFit,
    corners: Corners<Pixels>,
    playback: Playback,
) -> impl IntoElement + Styled {
    element(id.into(), image, (fit, corners), (playback, Play::Free))
}

pub fn held(
    id: impl Into<ElementId>,
    image: Arc<RenderImage>,
    fit: ObjectFit,
    corners: Corners<Pixels>,
) -> impl IntoElement + Styled {
    element(id.into(), image, (fit, corners), (FROM_START, Play::Held))
}

pub fn hovering(
    id: impl Into<ElementId>,
    image: Arc<RenderImage>,
    fit: ObjectFit,
    corners: Corners<Pixels>,
) -> impl IntoElement + Styled {
    element(id.into(), image, (fit, corners), (FROM_START, Play::Hover))
}
