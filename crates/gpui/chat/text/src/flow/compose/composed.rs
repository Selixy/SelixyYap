use std::{ops::Range, sync::Arc};

use gpui::{RenderImage, TextRun, Window};
use selixyyap_chat_core::ChatContext;
use selixyyap_core::emoji::card::{self, Target};
use selixyyap_markdown::{Part, Run, Shape};

use super::{Inset, Span};
use crate::inline::{Pen, emoji_side};

fn unicode_emoji(run: &Run) -> Option<String> {
    match card::target(run.link.as_deref()?)? {
        Target::Unicode(emoji) => selixyyap_gpui_constants::has(&emoji).then_some(emoji),
        Target::Custom(_) => None,
    }
}

fn twemoji(emoji: &str, side: f32, window: &Window) -> Option<Arc<RenderImage>> {
    selixyyap_gpui_constants::image(emoji, side, window.scale_factor())
}

#[derive(Default)]
pub(crate) struct Composed {
    pub(crate) text: String,
    pub(crate) runs: Vec<TextRun>,
    pub(crate) spans: Vec<Span>,
    pub(crate) insets: Vec<Inset>,
}

impl Composed {
    pub(crate) fn of(part: &Part, pen: &Pen, ctx: &ChatContext, window: &Window) -> Self {
        let mut composed = Self::default();
        let grounded = part.shape != Shape::Code;
        for run in &part.runs {
            let side = emoji_side(pen.size);
            let range = match (run.icon, &run.emoji, unicode_emoji(run)) {
                (Some(icon), _, _) => composed.push_place(icon, run, pen, window),
                (None, Some((url, alt)), _) => {
                    composed.push_emoji(ctx.pictures.get(url), side, alt.clone(), pen, window)
                }
                (None, None, Some(emoji)) => {
                    let picture = twemoji(&emoji, side, window);
                    composed.push_emoji(picture, side, emoji, pen, window)
                }
                (None, None, None) => composed.push(&run.text, pen.text_run(run.text.len(), run)),
            };
            composed.mark(Span::of(run, pen, range, grounded));
        }
        composed
    }

    pub(crate) fn push(&mut self, text: &str, style: TextRun) -> Range<usize> {
        let start = self.text.len();
        self.text.push_str(text);
        if !text.is_empty() {
            self.runs.push(style);
        }
        start..self.text.len()
    }
}
