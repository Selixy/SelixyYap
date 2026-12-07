use std::ops::Range;

use gpui::{
    App, Bounds, Canvas, Font, FontWeight, HighlightStyle, Hsla, Pixels, ShapedLine, SharedString,
    Styled, TextRun, TransformationMatrix, Window, canvas, point, px,
};

use crate::name::motion::squish;

pub(super) struct Face {
    pub(super) family: Option<SharedString>,
    pub(super) weight: FontWeight,
    pub(super) size: f32,
}

fn font(face: &Face, window: &Window) -> Font {
    let mut font = window.text_style().font();
    if let Some(family) = &face.family {
        font.family = family.clone();
    }
    font.weight = face.weight;
    font
}

fn shape(
    text: &SharedString,
    fills: &[(Range<usize>, HighlightStyle)],
    face: &Face,
    window: &Window,
) -> ShapedLine {
    let font = font(face, window);
    let runs: Vec<TextRun> = fills
        .iter()
        .map(|(range, fill)| TextRun {
            len: range.len(),
            font: font.clone(),
            color: fill.color.unwrap_or_default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        })
        .collect();
    window
        .text_system()
        .shape_line(text.clone(), px(face.size), &runs, None)
}

fn stretch(center: (f32, f32), (across, up): (f32, f32)) -> TransformationMatrix {
    TransformationMatrix {
        rotation_scale: [[across, 0.0], [0.0, up]],
        translation: [center.0 * (1.0 - across), center.1 * (1.0 - up)],
    }
}

fn paint(
    line: &ShapedLine,
    colors: &[Hsla],
    (bounds, time): (Bounds<Pixels>, f32),
    (window, cx): (&mut Window, &mut App),
) {
    let scale = window.scale_factor();
    let padding = (bounds.size.height - line.ascent - line.descent) / 2.0;
    let baseline = bounds.origin.y + padding + line.ascent;
    let middle = f32::from(bounds.origin.y + bounds.size.height / 2.0) * scale;
    let glyphs: Vec<_> = line
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
        .collect();
    for (turn, (font_id, glyph)) in glyphs.iter().enumerate() {
        let end = glyphs
            .get(turn + 1)
            .map_or(line.width, |next| next.1.position.x);
        let center = f32::from(bounds.origin.x + (glyph.position.x + end) / 2.0) * scale;
        let letter = line.text[..glyph.index].chars().count();
        let transformation = stretch((center, middle), squish(time, letter));
        let fill = colors.get(letter).copied().unwrap_or_default();
        let origin = point(bounds.origin.x + glyph.position.x, baseline);
        let size = line.font_size;
        if glyph.id.is_picture() {
            let top = point(origin.x, bounds.origin.y);
            window.paint_inline_picture(glyph.id, top, bounds.size.height, size, cx);
            continue;
        }
        let _ = if glyph.is_emoji {
            window.paint_emoji(origin, *font_id, glyph.id, size)
        } else {
            window.paint_glyph_transformed(origin, *font_id, glyph.id, size, fill, transformation)
        };
    }
}

pub(super) fn squished(
    text: &SharedString,
    fills: &[(Range<usize>, HighlightStyle)],
    (face, time): (&Face, f32),
    window: &Window,
) -> Option<Canvas<()>> {
    let still = (0..fills.len()).all(|index| squish(time, index) == (1.0, 1.0));
    if still {
        return None;
    }
    let line = shape(text, fills, face, window);
    let height = window.text_style().line_height_in_pixels(window.rem_size());
    let width = line.width;
    let colors: Vec<Hsla> = fills
        .iter()
        .map(|(_, fill)| fill.color.unwrap_or_default())
        .collect();
    Some(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| paint(&line, &colors, (bounds, time), (window, cx)),
        )
        .w(width)
        .h(height)
        .flex_none(),
    )
}
