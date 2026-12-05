use std::ops::Range;

use gpui::Hsla;
use selixyyap_core::emoji::card;
use selixyyap_markdown::{Class, Run};

use super::Composed;
use crate::inline::{Pen, Pill, ground};

pub(crate) struct Span {
    pub(crate) range: Range<usize>,
    pub(crate) link: Option<String>,
    pub(crate) pill: Option<Pill>,
    pub(crate) underline: Option<Hsla>,
}

impl Span {
    pub(crate) fn of(run: &Run, pen: &Pen, range: Range<usize>, grounded: bool) -> Option<Self> {
        let pill = ground(run, pen.ink, &pen.theme).filter(|_| grounded);
        let underlined = matches!(Class::of(run), Class::Link | Class::Coloured);
        let underline = run
            .link
            .as_deref()
            .filter(|link| underlined && !link.starts_with(card::LINK))
            .map(|_| pen.ink_of(run));
        (run.link.is_some() || pill.is_some()).then(|| Self {
            range,
            link: run.link.clone(),
            pill,
            underline,
        })
    }
}

impl Composed {
    pub(crate) fn mark(&mut self, span: Option<Span>) {
        let Some(span) = span else {
            return;
        };
        match self.spans.last_mut() {
            Some(last)
                if last.range.end == span.range.start
                    && last.link == span.link
                    && last.pill == span.pill =>
            {
                last.range.end = span.range.end;
            }
            _ => self.spans.push(span),
        }
    }
}
