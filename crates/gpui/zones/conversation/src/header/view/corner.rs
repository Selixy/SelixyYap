use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, IntoElement, ParentElement, Pixels, Point, Styled, canvas, div, point, px,
};
use selixyyap_gpui_kit::metrics;

pub(super) fn cornered(
    button: impl IntoElement,
    corner: Rc<Cell<Point<Pixels>>>,
    shift: Point<Pixels>,
) -> AnyElement {
    let place = canvas(
        move |bounds, _, _| corner.set(bounds.bottom_right() + shift),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full();
    div()
        .relative()
        .child(button)
        .child(place)
        .into_any_element()
}

pub(super) fn popout_shift() -> Point<Pixels> {
    point(
        px(metrics::BORDER),
        px(metrics::SPACE_XS - metrics::BORDER),
    )
}
