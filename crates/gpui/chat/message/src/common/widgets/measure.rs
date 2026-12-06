use std::{cell::Cell, rc::Rc};

use gpui::{Bounds, Corner, IntoElement, Pixels, Point, Styled, canvas, point, px};
use selixyyap_gpui_kit::metrics;

pub(crate) type Measured = Rc<Cell<Bounds<Pixels>>>;

pub(crate) fn measure() -> (Measured, impl IntoElement) {
    let measured: Measured = Rc::default();
    let filled = measured.clone();
    let probe = canvas(move |bounds, _, _| filled.set(bounds), |_, (), _, _| {})
        .absolute()
        .size_full();
    (measured, probe)
}

pub(crate) fn picker_corner(bounds: Bounds<Pixels>, anchor: Corner) -> Point<Pixels> {
    let gap = px(metrics::REACTION_PICKER_GAP);
    match anchor {
        Corner::TopLeft | Corner::BottomLeft => point(bounds.right() + gap, bounds.top()),
        Corner::TopRight | Corner::BottomRight => point(bounds.left() - gap, bounds.top()),
    }
}
