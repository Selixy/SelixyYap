use gpui::{
    App, Bounds, Entity, IntoElement, Pixels, Point, SharedString, TextRun, UnderlineStyle, Window,
    px,
};

use super::spans::spanned;
use crate::{
    TextInput, color,
    elements::control::text_input::view::layout::{MASK, TextLayout},
    metrics, theme,
};

pub(crate) struct TextElement {
    pub(super) input: Entity<TextInput>,
}

impl TextElement {
    pub(crate) fn new(input: Entity<TextInput>) -> Self {
        Self { input }
    }

    pub(super) fn shown(&self, window: &Window, cx: &App) -> (SharedString, Vec<TextRun>) {
        let input = self.input.read(cx);
        let style = window.text_style();
        let empty = input.content.is_empty();
        let text: SharedString = if empty {
            input.placeholder.clone()
        } else if input.masked {
            input.content.chars().map(|_| MASK).collect::<String>().into()
        } else {
            input.content.clone().into()
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color: if empty {
                color(theme(cx).faint)
            } else {
                style.color
            },
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let Some(marked) = input.marked.clone().filter(|_| !empty && !input.masked) else {
            let wave = color(theme(cx).danger);
            let runs = input.spell_runs(&run, wave).filter(|_| !empty && !input.masked);
            let runs = runs.unwrap_or_else(|| vec![run]);
            let spans: &[_] = if empty || input.masked {
                &[]
            } else {
                &input.spans
            };
            return (text, spanned(runs, spans, window));
        };
        let underline = Some(UnderlineStyle {
            color: Some(run.color),
            thickness: px(metrics::BORDER),
            wavy: false,
        });
        let part = |len, underline| TextRun {
            len,
            underline,
            ..run.clone()
        };
        let runs = [
            part(marked.start, None),
            part(marked.len(), underline),
            part(text.len() - marked.end, None),
        ];
        (text, runs.into_iter().filter(|run| run.len > 0).collect())
    }

    pub(super) fn scrolled(
        &self,
        layout: &TextLayout,
        bounds: Bounds<Pixels>,
        cx: &App,
    ) -> Point<Pixels> {
        let input = self.input.read(cx);
        let caret = layout.point_for_index(input.cursor());
        let keep = |scroll: Pixels, from: Pixels, span: Pixels, shown: Pixels, whole: Pixels| {
            scroll
                .min(from)
                .max(from + span - shown)
                .min(whole - shown)
                .max(px(0.))
        };
        let width = px(metrics::CARET_WIDTH);
        let mut scroll = input.view.scroll;
        scroll.x = if input.is_multiline() {
            px(0.)
        } else {
            let whole = layout.width() + width;
            keep(scroll.x, caret.x, width, bounds.size.width, whole)
        };
        scroll.y = keep(
            scroll.y,
            caret.y,
            layout.line_height(),
            bounds.size.height,
            layout.height(),
        );
        scroll
    }
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}
