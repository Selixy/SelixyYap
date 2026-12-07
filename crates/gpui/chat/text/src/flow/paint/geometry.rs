use std::ops::Range;

use gpui::{Bounds, Pixels, SharedString, TextLayout, point, size};

use crate::flow::{Bind, Inset, Span};

pub(crate) struct Placed {
    pub(crate) text: SharedString,
    pub(crate) layout: TextLayout,
    pub(crate) spans: Vec<Span>,
    pub(crate) insets: Vec<Inset>,
    pub(crate) bind: Option<Bind>,
    pub(crate) found: Vec<Range<usize>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Slot {
    pub(crate) row: Bounds<Pixels>,
    pub(crate) ascent: Pixels,
    pub(crate) descent: Pixels,
}

impl Slot {
    pub(crate) fn content(&self) -> Bounds<Pixels> {
        let height = self.ascent + self.descent;
        let top = (self.row.size.height - height) / 2.0;
        Bounds {
            origin: point(self.row.origin.x, self.row.origin.y + top),
            size: size(self.row.size.width, height),
        }
    }

    pub(crate) fn baseline(&self) -> Pixels {
        self.content().origin.y + self.ascent
    }
}

fn rows(starts: &[usize], len: usize, range: Range<usize>) -> Vec<(usize, Range<usize>)> {
    starts
        .iter()
        .enumerate()
        .filter_map(|(row, &start)| {
            let end = starts.get(row + 1).copied().unwrap_or(len);
            let part = range.start.max(start)..range.end.min(end);
            (!part.is_empty()).then_some((row, part))
        })
        .collect()
}

impl Placed {
    pub(crate) fn slots(&self, range: Range<usize>) -> Vec<Slot> {
        let mut slots = Vec::new();
        let mut first = 0;
        for hard in self.text.split('\n') {
            let start = first;
            first += hard.len() + 1;
            if range.end <= start || range.start >= start + hard.len() {
                continue;
            }
            let (Some(line), Some(origin)) = (
                self.layout.line_layout_for_index(start),
                self.layout.position_for_index(start),
            ) else {
                continue;
            };
            let flat = &line.unwrapped_layout;
            let wraps = line.wrap_boundaries.iter().filter_map(|wrap| {
                let run = flat.runs.get(wrap.run_ix)?;
                run.glyphs.get(wrap.glyph_ix).map(|glyph| glyph.index)
            });
            let starts: Vec<usize> = std::iter::once(0).chain(wraps).collect();
            let local = range.start.saturating_sub(start)..range.end - start;
            let height = self.layout.line_height();
            for (row, part) in rows(&starts, hard.len(), local) {
                let left = flat.x_for_index(starts[row]);
                let x = flat.x_for_index(part.start) - left;
                let width = flat.x_for_index(part.end) - left - x;
                slots.push(Slot {
                    row: Bounds {
                        origin: point(origin.x + x, origin.y + height * row as f32),
                        size: size(width, height),
                    },
                    ascent: flat.ascent,
                    descent: flat.descent,
                });
            }
        }
        slots
    }
}

#[cfg(test)]
mod tests {
    use super::rows;

    #[test]
    fn splits_a_range_over_wrapped_rows() {
        let starts = [0, 6, 12];
        assert_eq!(
            rows(&starts, 15, 4..13),
            [(0, 4..6), (1, 6..12), (2, 12..13)]
        );
        assert_eq!(rows(&starts, 15, 6..9), [(1, 6..9)]);
    }
}
