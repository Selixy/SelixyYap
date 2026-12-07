use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, px};

const LEFT: f32 = 631.0;
const TOP: f32 = 25.0;
const PITCH: f32 = 38.0;

pub(super) fn stack(faces: [AnyElement; 3]) -> impl IntoElement {
    faces
        .into_iter()
        .enumerate()
        .fold(div(), |layer, (index, face)| {
            layer.child(
                div()
                    .absolute()
                    .left(px(LEFT))
                    .top(px(TOP + index as f32 * PITCH))
                    .child(face),
            )
        })
}
