use gpui::{Pixels, Point};

use crate::flow::paint::Placed;

impl Placed {
    fn after(&self, index: usize) -> usize {
        self.text[index..]
            .chars()
            .next()
            .map_or(index, |ch| index + ch.len_utf8())
    }

    fn inside(&self, index: usize) -> Option<&std::ops::Range<usize>> {
        self.insets
            .iter()
            .map(|inset| &inset.range)
            .find(|range| range.start < index && index < range.end)
    }

    pub(crate) fn boundary(&self, point: Point<Pixels>) -> usize {
        let (Ok(index) | Err(index)) = self.layout.index_for_position(point);
        let index = index.min(self.text.len());
        if let Some(range) = self.inside(index) {
            let slot = self.slots(range.clone()).first().copied();
            let middle = slot.map(|slot| slot.row.origin.x + slot.row.size.width / 2.0);
            return match middle {
                Some(middle) if point.x > middle => range.end,
                _ => range.start,
            };
        }
        let next = self.after(index);
        match (
            self.layout.position_for_index(index),
            self.layout.position_for_index(next),
        ) {
            (Some(left), Some(right))
                if left.y == right.y && point.x > (left.x + right.x) / 2.0 =>
            {
                next
            }
            _ => index,
        }
    }
}
