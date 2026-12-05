use std::time::Duration;

use gpui::{Context, ListScrollEvent};
use selixyyap_core::application::AppState;

use super::Timeline;

const SETTLE: Duration = Duration::from_millis(80);
const SPAN: usize = 20;

#[derive(Clone, Copy)]
pub(super) struct Seen {
    first: usize,
    last: usize,
    at_end: bool,
}

impl Seen {
    pub(super) fn scrolled(event: &ListScrollEvent) -> Self {
        Self {
            first: event.visible_range.start,
            last: event.visible_range.end.saturating_sub(1),
            at_end: !event.is_scrolled,
        }
    }
}

fn loading(state: &AppState) -> (bool, bool) {
    (state.loading_history, state.loading_later)
}

impl Timeline {
    pub(in crate::timeline) fn report_current(&mut self, cx: &mut Context<'_, Self>) {
        let count = self.rows.len();
        if count == 0 {
            return;
        }
        let top = self.list.logical_scroll_top().item_ix;
        let at_end = top >= count;
        let first = if at_end {
            count.saturating_sub(SPAN)
        } else {
            top
        };
        let last = (first + SPAN).min(count - 1);
        let seen = Seen {
            first,
            last,
            at_end,
        };
        self.report(seen, cx);
    }

    pub(super) fn report(&mut self, seen: Seen, cx: &mut Context<'_, Self>) {
        self.seen = Some(seen);
        if self.pending.is_some() {
            return;
        }
        self.pending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            this.update(cx, |timeline, cx| timeline.flush(cx)).ok();
        }));
    }

    fn flush(&mut self, cx: &mut Context<'_, Self>) {
        self.pending = None;
        let Some(seen) = self.seen.take() else {
            return;
        };
        self.session.update(cx, |session, cx| {
            let before = loading(session.state());
            session.visible(seen.first, seen.last, seen.at_end);
            session.let_go_pictures(cx);
            if loading(session.state()) != before {
                cx.notify();
            }
        });
    }
}
