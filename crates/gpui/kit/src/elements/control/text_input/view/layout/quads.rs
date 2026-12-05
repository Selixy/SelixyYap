use std::ops::Range;

use gpui::{Bounds, Hsla, PaintQuad, Pixels, Point, fill, point, px, size};

use super::TextLayout;
use crate::metrics;

impl TextLayout {
    pub(crate) fn selection_quads(
        &self,
        range: &Range<usize>,
        origin: Point<Pixels>,
        width: Pixels,
        ink: Hsla,
    ) -> Vec<PaintQuad> {
        if range.is_empty() {
            return Vec::new();
        }
        let first = self.point_for_index(range.start);
        let last = self.point_for_index(range.end);
        let row = self.line_height;
        let quad = |from: Point<Pixels>, to: Point<Pixels>| {
            fill(Bounds::from_corners(origin + from, origin + to), ink)
        };
        if first.y == last.y {
            return vec![quad(first, point(last.x, last.y + row))];
        }
        let middle = quad(point(px(0.), first.y + row), point(width, last.y));
        vec![
            quad(first, point(width, first.y + row)),
            middle,
            quad(point(px(0.), last.y), point(last.x, last.y + row)),
        ]
    }

    pub(crate) fn caret_quad(&self, index: usize, origin: Point<Pixels>, ink: Hsla) -> PaintQuad {
        let at = origin + self.point_for_index(index);
        let caret = size(px(metrics::CARET_WIDTH), self.line_height);
        fill(Bounds::new(at, caret), ink)
    }
}
