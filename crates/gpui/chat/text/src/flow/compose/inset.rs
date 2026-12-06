use std::{ops::Range, sync::Arc};

use gpui::{Hsla, RenderImage, SharedString, Window, px};
use selixyyap_markdown::PlaceIcon;

use super::Composed;
use crate::inline::Pen;

pub(crate) const TAIL_SIZE: f32 = 10.0;
const WIDE_SPACE: &str = "\u{2003}";
const FILL: &str = ".";
const TAIL_GAP: &str = " ";

pub(crate) enum Content {
    Picture {
        image: Option<Arc<RenderImage>>,
        side: f32,
        alt: String,
    },
    Words {
        text: SharedString,
        ink: Hsla,
    },
    Place {
        icon: PlaceIcon,
        size: f32,
        ink: Hsla,
    },
}

pub(crate) struct Inset {
    pub(crate) range: Range<usize>,
    pub(crate) content: Content,
}

impl Inset {
    pub(crate) fn copy(&self) -> &str {
        match &self.content {
            Content::Picture { alt, .. } => alt,
            Content::Words { text, .. } => text,
            Content::Place { icon, .. } => icon.copy(),
        }
    }
}

fn fills(target: f32, base: f32, fill: f32) -> usize {
    if fill <= 0.0 {
        return 0;
    }
    ((target - base) / fill).ceil().max(0.0) as usize
}

pub(crate) fn width_of(text: &'static str, pen: &Pen, window: &Window) -> f32 {
    let run = pen.blank(text.len());
    let line = window
        .text_system()
        .shape_line(text.into(), px(pen.size), &[run], None);
    f32::from(line.width)
}

impl Composed {
    fn reserve(
        &mut self,
        width: f32,
        content: Content,
        pen: &Pen,
        window: &Window,
    ) -> Range<usize> {
        let base = width_of(WIDE_SPACE, pen, window);
        let count = fills(width, base, width_of(FILL, pen, window));
        let room = format!("{WIDE_SPACE}{}", FILL.repeat(count));
        let range = self.push(&room, pen.blank(room.len()));
        self.insets.push(Inset {
            range: range.clone(),
            content,
        });
        range
    }

    pub(crate) fn push_emoji(
        &mut self,
        image: Option<Arc<RenderImage>>,
        side: f32,
        alt: String,
        pen: &Pen,
        window: &Window,
    ) -> Range<usize> {
        self.reserve(side, Content::Picture { image, side, alt }, pen, window)
    }

    pub(crate) fn push_tail(&mut self, text: SharedString, ink: Hsla, pen: &Pen, window: &Window) {
        let run = pen.blank(text.len());
        let shaped = window
            .text_system()
            .shape_line(text.clone(), px(TAIL_SIZE), &[run], None);
        self.push(TAIL_GAP, pen.blank(TAIL_GAP.len()));
        self.reserve(
            f32::from(shaped.width),
            Content::Words { text, ink },
            pen,
            window,
        );
    }
}
