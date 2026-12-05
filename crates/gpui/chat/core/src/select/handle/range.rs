use std::ops::Range;

use gpui::{App, Window};

use super::Selection;
use crate::select::model::BlockKey;

impl Selection {
    pub fn range_for(&self, key: &BlockKey, len: usize) -> Option<(Range<usize>, bool)> {
        self.state.borrow().range_for(key, len)
    }

    pub fn heading_selected(&self, owner: &str) -> bool {
        let state = self.state.borrow();
        let Some(span) = state.span() else {
            return false;
        };
        let rank = state.ranks.get(owner).copied().unwrap_or(usize::MAX);
        let (low, high) = (state.rank(span.low), state.rank(span.high));
        let first = span.high.key.slot == 0 && span.high.key.part == 0 && span.high.offset == 0;
        low < rank && (rank < high || (rank == high && !first))
    }

    pub fn is_empty(&self) -> bool {
        self.state.borrow().span().is_none()
    }

    pub fn clear(&self, cx: &mut App) {
        let mut state = self.state.borrow_mut();
        let shown = state.anchor.take().is_some() | state.head.take().is_some();
        state.dragging = false;
        if let (true, Some(view)) = (shown, state.view) {
            cx.notify(view);
        }
    }

    pub fn focus(&self, window: &mut Window) {
        let focus = self.focus_handle();
        window.focus(&focus);
    }
}
