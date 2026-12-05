use gpui::{Hsla, IntoElement, PathBuilder, Styled, canvas, point, px};

use crate::metrics;

pub(super) fn arrow(ink: Hsla) -> impl IntoElement {
    let half = metrics::FORMAT_BAR_ARROW;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let mut path = PathBuilder::fill();
            path.move_to(bounds.origin);
            path.line_to(bounds.origin + point(px(2.0 * half), px(0.)));
            path.line_to(bounds.origin + point(px(half), px(half)));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .w(px(2.0 * half))
    .h(px(half))
}
