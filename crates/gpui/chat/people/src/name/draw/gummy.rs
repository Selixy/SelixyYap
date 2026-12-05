use std::ops::Range;

use gpui::{
    Div, Font, FontWeight, HighlightStyle, ParentElement, SharedString, Styled, Window, div, px,
};
use selixyyap_gpui_kit::metrics;

use crate::name::motion::squish;

const REST: f32 = 0.5;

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

fn advance(font: &Font, size: f32, letter: char, window: &Window) -> f32 {
    let system = window.text_system();
    let id = system.resolve_font(font);
    system
        .advance(id, px(size), letter)
        .map_or(size * REST, |advance| f32::from(advance.width))
}

pub(super) fn squished(
    text: &str,
    fills: &[(Range<usize>, HighlightStyle)],
    (face, time): (&Face, f32),
    window: &Window,
) -> Option<Div> {
    let steps: Vec<(f32, f32)> = (0..fills.len()).map(|index| squish(time, index)).collect();
    if steps.iter().all(|step| *step == (1.0, 1.0)) {
        return None;
    }
    let font = font(face, window);
    let row = div().flex().items_center().h(px(metrics::LINE_HEIGHT));
    Some(
        row.children(
            fills
                .iter()
                .zip(steps)
                .map(|((range, fill), (across, up))| {
                    let letter = text[range.clone()].chars().next().unwrap_or(' ');
                    let width = advance(&font, face.size, letter, window) * across;
                    div()
                        .flex_none()
                        .flex()
                        .justify_center()
                        .w(px(width))
                        .text_size(px(face.size * (1.0 + up) / 2.0))
                        .text_color(fill.color.unwrap_or_default())
                        .child(SharedString::from(letter.to_string()))
                }),
        ),
    )
}
