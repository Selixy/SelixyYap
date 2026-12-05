use std::ops::Range;

use super::{BlockKey, Pos, State, Unit};

pub(crate) struct Span<'a> {
    pub(crate) low: &'a Pos,
    pub(crate) high: &'a Pos,
    pub(crate) low_unit: &'a Unit,
    pub(crate) high_unit: &'a Unit,
}

impl State {
    pub(crate) fn span(&self) -> Option<Span<'_>> {
        let (anchor, head) = (self.anchor.as_ref()?, self.head.as_ref()?);
        let (low_unit, low) = if self.before(&head.start, &anchor.start) {
            (head, &head.start)
        } else {
            (anchor, &anchor.start)
        };
        let (high_unit, high) = if self.before(&anchor.end, &head.end) {
            (head, &head.end)
        } else {
            (anchor, &anchor.end)
        };
        (self.before(low, high)).then_some(Span {
            low,
            high,
            low_unit,
            high_unit,
        })
    }

    pub(crate) fn range_for(&self, key: &BlockKey, len: usize) -> Option<(Range<usize>, bool)> {
        let span = self.span()?;
        let rank =
            |owner: &gpui::SharedString| self.ranks.get(owner).copied().unwrap_or(usize::MAX);
        let here = (rank(&key.owner), key);
        if here < (rank(&span.low.key.owner), &span.low.key)
            || here > (rank(&span.high.key.owner), &span.high.key)
        {
            return None;
        }
        let start = if *key == span.low.key {
            span.low.offset
        } else {
            0
        };
        let end = if *key == span.high.key {
            span.high.offset
        } else {
            len
        };
        let more = *key != span.high.key;
        (start < end).then_some((start..end, more))
    }
}
