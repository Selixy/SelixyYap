use super::{InlinePicture, InlinePictures, PictureRule};
use crate::{FontRun, LineLayout, Pixels, ShapedGlyph, TextSystem, point, px};

fn found(
    text: &str,
    runs: &[FontRun],
    text_system: &TextSystem,
    source: &dyn InlinePictures,
) -> Vec<InlinePicture> {
    let mut found = Vec::new();
    source.find(text, &mut found);
    found.retain(|picture| {
        let mut end = 0;
        let run = runs.iter().find(|run| {
            end += run.len;
            picture.range.start < end
        });
        run.and_then(|run| text_system.get_font_for_id(run.font_id))
            .is_none_or(|font| !source.literal(&font.family))
    });
    found
}

struct Shift<'a> {
    waiting: std::iter::Peekable<std::slice::Iter<'a, InlinePicture>>,
    open: Option<(usize, Pixels)>,
    delta: Pixels,
    advance: Pixels,
}

impl Shift<'_> {
    fn close(&mut self, index: usize, x: Pixels) {
        if let Some((end, start)) = self.open
            && index >= end
        {
            self.delta += self.advance - (x - start);
            self.open = None;
        }
    }

    fn glyph(&mut self, mut glyph: ShapedGlyph, rule: &PictureRule) -> Option<ShapedGlyph> {
        self.close(glyph.index, glyph.position.x);
        if self.open.is_some() {
            return None;
        }
        while self
            .waiting
            .next_if(|picture| picture.range.end <= glyph.index)
            .is_some()
        {}
        let starting = self
            .waiting
            .next_if(|picture| picture.range.start <= glyph.index);
        let x = glyph.position.x;
        glyph.position = point(x + self.delta, glyph.position.y);
        if let Some(picture) = starting {
            self.open = Some((picture.range.end, x));
            glyph.id = rule.glyph(&picture.key);
            glyph.index = picture.range.start;
            glyph.is_emoji = false;
        }
        Some(glyph)
    }
}

/// Gives each picture of a shaped line one glyph of its own width, and moves what follows.
pub(crate) fn apply(
    layout: &mut LineLayout,
    text: &str,
    runs: &[FontRun],
    text_system: &TextSystem,
) {
    let Some(source) = text_system.pictures.source() else {
        return;
    };
    let pictures = found(text, runs, text_system, source.as_ref());
    if pictures.is_empty() {
        return;
    }
    let room = source.room(layout.font_size);
    let mut shift = Shift {
        waiting: pictures.iter().peekable(),
        open: None,
        delta: px(0.),
        advance: room.side + room.gap * 2.,
    };
    for run in &mut layout.runs {
        let glyphs = std::mem::take(&mut run.glyphs);
        run.glyphs = glyphs
            .into_iter()
            .filter_map(|glyph| shift.glyph(glyph, &text_system.pictures))
            .collect();
    }
    layout.runs.retain(|run| !run.glyphs.is_empty());
    shift.close(usize::MAX, layout.width);
    layout.width += shift.delta;
}
