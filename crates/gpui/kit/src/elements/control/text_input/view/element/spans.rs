// The looks a field's owner lays over ranges of its text: formatting and mentions.
use std::ops::Range;

use gpui::{Context, FontStyle, FontWeight, Hsla, StrikethroughStyle, TextRun, UnderlineStyle, px};
use gpui::{SharedString, Window};

use crate::{TextInput, code_family, metrics};

#[derive(Clone, Default, PartialEq)]
pub struct TextSpan {
    pub range: Range<usize>,
    pub ink: Option<Hsla>,
    pub ground: Option<Hsla>,
    pub radius: f32,
    pub pad: f32,
    pub weight: Option<FontWeight>,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
}

impl TextInput {
    pub fn set_spans(&mut self, spans: Vec<TextSpan>, cx: &mut Context<'_, Self>) {
        if self.spans != spans {
            self.spans = spans;
            cx.notify();
        }
    }
}

fn dress(run: &mut TextRun, span: &TextSpan, mono: Option<&SharedString>) {
    run.color = span.ink.unwrap_or(run.color);
    run.font.weight = span.weight.unwrap_or(run.font.weight);
    if span.italic {
        run.font.style = FontStyle::Italic;
    }
    if span.underline {
        run.underline = Some(UnderlineStyle {
            thickness: px(metrics::BORDER),
            ..UnderlineStyle::default()
        });
    }
    if span.strike {
        run.strikethrough = Some(StrikethroughStyle {
            thickness: px(metrics::BORDER),
            ..StrikethroughStyle::default()
        });
    }
    if let Some(mono) = mono.filter(|_| span.code) {
        run.font.family = mono.clone();
    }
}

pub(super) fn spanned(runs: Vec<TextRun>, spans: &[TextSpan], window: &Window) -> Vec<TextRun> {
    if spans.is_empty() {
        return runs;
    }
    let mono = code_family(window);
    let mut out = Vec::with_capacity(runs.len() + spans.len() * 2);
    let mut start = 0;
    for run in runs {
        let end = start + run.len;
        while start < end {
            let edges = spans.iter().flat_map(|s| [s.range.start, s.range.end]);
            let stop = edges.filter(|&at| at > start).min().map_or(end, |at| at.min(end));
            let mut part = TextRun {
                len: stop - start,
                ..run.clone()
            };
            for span in spans.iter().filter(|span| span.range.contains(&start)) {
                dress(&mut part, span, mono.as_ref());
            }
            out.push(part);
            start = stop;
        }
    }
    out
}
