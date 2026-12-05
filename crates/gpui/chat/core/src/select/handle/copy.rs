use gpui::{App, ClipboardItem, SharedString};

use super::Selection;
use crate::select::model::{BlockKey, Span, State};

fn blocks<'a>(
    state: &'a State,
    owner: &'a SharedString,
    after: Option<&'a BlockKey>,
    before: Option<&'a BlockKey>,
) -> impl Iterator<Item = String> + 'a {
    state
        .blocks
        .iter()
        .filter(move |block| &block.key.owner == owner)
        .filter(move |block| after.is_none_or(|key| block.key > *key))
        .filter(move |block| before.is_none_or(|key| block.key < *key))
        .map(|block| block.flow.text(0..block.flow.length()))
}

fn between(state: &State, span: &Span<'_>) -> Vec<String> {
    let ranks = (state.rank(span.low) + 1)..state.rank(span.high);
    match (state.order.get(ranks), &state.provider) {
        (Some(items), Some(copying)) => items
            .iter()
            .filter_map(|item| (copying.whole)(item))
            .collect(),
        _ => Vec::new(),
    }
}

fn whole(state: &State, span: &Span<'_>) -> Vec<String> {
    let (low, high) = (&span.low.key, &span.high.key);
    let same = low.owner == high.owner;
    let mut parts = vec![
        span.low_unit
            .flow
            .text(span.low.offset..span.low_unit.flow.length()),
    ];
    parts.extend(blocks(state, &low.owner, Some(low), same.then_some(high)));
    if !same {
        parts.extend(between(state, span));
        parts.extend(
            state
                .provider
                .as_ref()
                .and_then(|copying| (copying.heading)(&high.owner)),
        );
        parts.extend(blocks(state, &high.owner, None, Some(high)));
    }
    parts.push(span.high_unit.flow.text(0..span.high.offset));
    parts
}

impl Selection {
    pub fn text(&self) -> Option<String> {
        let state = self.state.borrow();
        let span = state.span()?;
        if span.low.key == span.high.key {
            let flow = &span.low_unit.flow;
            return Some(flow.text(span.low.offset..span.high.offset));
        }
        Some(whole(&state, &span).join("\n"))
    }

    pub fn copy(&self, cx: &mut App) {
        if let Some(text) = self.text() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    pub fn publish(&self, cx: &mut App) {
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        if let Some(text) = self.text() {
            cx.write_to_primary(ClipboardItem::new_string(text));
        }
        #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
        let _ = cx;
    }
}
