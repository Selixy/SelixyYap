use std::ops::Range;

use gpui::{HighlightStyle, Hsla, Rgba};
use selixyyap_core::chat::NameStyle;
use selixyyap_gpui_kit::rgb_color;

use crate::name::motion::prism_phase;

const GRADIENT: u8 = 2;
const GLOW: u8 = 6;
const PRISM: u8 = 7;
const GUMMY: u8 = 8;

fn between(from: u32, to: u32, at: f32) -> Hsla {
    let (from, to) = (Rgba::from(rgb_color(from)), Rgba::from(rgb_color(to)));
    let mix = |from: f32, to: f32| from + (to - from) * at;
    Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: 1.0,
    }
    .into()
}

fn along(colors: &[u32], at: f32) -> Hsla {
    let last = colors.len() - 1;
    let place = at.clamp(0.0, 1.0) * last as f32;
    let index = (place as usize).min(last.saturating_sub(1));
    between(
        colors[index],
        colors[(index + 1).min(last)],
        place - index as f32,
    )
}

fn spread(text: &str, colors: &[u32], (length, phase): (f32, f32)) -> Vec<(Range<usize>, Hsla)> {
    text.char_indices()
        .enumerate()
        .map(|(turn, (start, letter))| {
            let range = start..start + letter.len_utf8();
            let at = turn as f32 / length + phase;
            (
                range,
                along(colors, if phase > 0.0 { at.fract() } else { at }),
            )
        })
        .collect()
}

fn alternating(text: &str, colors: &[u32]) -> Vec<(Range<usize>, Hsla)> {
    let mut turn = 0;
    text.char_indices()
        .map(|(start, letter)| {
            let fill = rgb_color(colors[turn % colors.len()]);
            if !letter.is_whitespace() {
                turn += 1;
            }
            (start..start + letter.len_utf8(), fill)
        })
        .collect()
}

pub(super) fn letters(
    style: NameStyle,
    text: &str,
    time: f32,
) -> Option<Vec<(Range<usize>, HighlightStyle)>> {
    let colors = style.colors();
    if colors.len() < 2 {
        return None;
    }
    let count = text.chars().count().max(1) as f32;
    let last = text.chars().count().saturating_sub(1).max(1) as f32;
    let fills = match style.effect {
        GRADIENT | GLOW => spread(text, colors, (last, 0.0)),
        PRISM => spread(
            text,
            &[colors, &colors[..1]].concat(),
            (count, prism_phase(time)),
        ),
        GUMMY => alternating(text, colors),
        _ => return None,
    };
    Some(
        fills
            .into_iter()
            .map(|(range, fill)| (range, HighlightStyle::color(fill)))
            .collect(),
    )
}
