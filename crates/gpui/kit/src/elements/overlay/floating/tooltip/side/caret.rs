use gpui::{Hsla, IntoElement, PathBuilder, Pixels, Point, Styled, canvas, point, px};

use crate::metrics;

const BASE: f32 = 16.0;
const SHOULDER: f32 = 7.07;
const BULGE: f32 = 8.57;
const SHOULDERS: [f32; 2] = [10.34, 5.66];
const BENDS: [f32; 2] = [9.14, 6.86];

fn outline(path: &mut PathBuilder, origin: Point<Pixels>) {
    let depth = metrics::SIDE_TOOLTIP_CARET_DEPTH;
    let at = |back: f32, down: f32| origin + point(px(depth - back), px(down));
    path.move_to(at(0.0, BASE));
    path.line_to(at(SHOULDER, SHOULDERS[0]));
    path.cubic_bezier_to(
        at(SHOULDER, SHOULDERS[1]),
        at(BULGE, BENDS[0]),
        at(BULGE, BENDS[1]),
    );
    path.line_to(at(0.0, 0.0));
}

pub(super) fn caret(ground: Hsla, ring: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let mut fill = PathBuilder::fill();
            outline(&mut fill, bounds.origin);
            fill.close();
            let mut edge = PathBuilder::stroke(px(metrics::BORDER));
            outline(&mut edge, bounds.origin);
            for (path, ink) in [(fill, ground), (edge, ring)] {
                if let Ok(path) = path.build() {
                    window.paint_path(path, ink);
                }
            }
        },
    )
    .w(px(metrics::SIDE_TOOLTIP_CARET_DEPTH))
    .h(px(BASE))
}
