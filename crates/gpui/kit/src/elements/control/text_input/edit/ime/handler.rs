use std::ops::Range;

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window, size};

use super::utf16::{offset_from_utf16, range_from_utf16, range_to_utf16};
use crate::{TextInput, metrics};

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<String> {
        let range = range_from_utf16(&self.content, &range);
        actual.replace(range_to_utf16(&self.content, &range));
        self.content.get(range).map(str::to_owned)
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled: bool,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: range_to_utf16(&self.content, &self.selected),
            reversed: self.reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Range<usize>> {
        let marked = self.marked.as_ref()?;
        Some(range_to_utf16(&self.content, marked))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<'_, Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        match range {
            Some(range) => self.replace(range_from_utf16(&self.content, &range), text, cx),
            None => self.insert(text, cx),
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let start = match (&range, &self.marked) {
            (Some(range), _) => offset_from_utf16(&self.content, range.start),
            (None, Some(marked)) => marked.start,
            (None, None) => self.selected.start,
        };
        let text = self.sanitized(text);
        self.replace_text_in_range(range, &text, window, cx);
        self.marked = (!text.is_empty()).then(|| start..start + text.len());
        if let Some(selected) = selected {
            let selected = range_from_utf16(&text, &selected);
            self.selected = start + selected.start..start + selected.end;
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _element: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<Bounds<Pixels>> {
        let start = offset_from_utf16(&self.content, range.start);
        let layout = &self.view.layout;
        let origin = self.view.origin + layout.point_for_index(start);
        let caret = size(gpui::px(metrics::CARET_WIDTH), layout.line_height());
        Some(Bounds::new(origin, caret))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<'_, Self>,
    ) -> Option<usize> {
        let index = self.view.layout.index_for_point(point - self.view.origin);
        Some(range_to_utf16(&self.content, &(index..index)).start)
    }
}
