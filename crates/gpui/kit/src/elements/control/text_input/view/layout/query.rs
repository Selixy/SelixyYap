use gpui::{Pixels, Point, point, px};

use super::TextLayout;

impl TextLayout {
    pub(crate) fn height(&self) -> Pixels {
        self.line_height * self.rows()
    }

    pub(crate) fn width(&self) -> Pixels {
        self.lines
            .iter()
            .map(|line| line.size(self.line_height).width)
            .fold(px(0.), Pixels::max)
    }

    pub(crate) fn point_for_index(&self, index: usize) -> Point<Pixels> {
        let index = self.shown_index(index, false);
        let (mut start, mut top) = (0, px(0.));
        for line in &self.lines {
            if index <= start + line.len() {
                let found = line.position_for_index(index - start, self.line_height);
                return found.unwrap_or_default() + point(px(0.), top);
            }
            start += line.len() + 1;
            top += line.size(self.line_height).height;
        }
        point(px(0.), top)
    }

    pub(crate) fn index_for_point(&self, at: Point<Pixels>) -> usize {
        if at.y < px(0.) {
            return 0;
        }
        let (mut start, mut top) = (0, px(0.));
        for line in &self.lines {
            let height = line.size(self.line_height).height;
            if at.y < top + height {
                let local = point(at.x, at.y - top);
                let found = line.closest_index_for_position(local, self.line_height);
                let found = start + found.unwrap_or_else(|nearest| nearest);
                return self.shown_index(found, true);
            }
            start += line.len() + 1;
            top += height;
        }
        self.shown_index(start.saturating_sub(1), true)
    }
}
