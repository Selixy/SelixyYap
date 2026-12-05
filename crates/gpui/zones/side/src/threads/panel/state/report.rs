use std::{ops::Range, time::Duration};

use gpui::Context;
use selixyyap_core::application::Action;

use super::ThreadPanel;

const SETTLE: Duration = Duration::from_millis(80);
const SPAN: usize = 20;
const MARGIN: usize = 6;
const NEAR_START: usize = 3;

impl ThreadPanel {
    pub(super) fn report_current(&mut self, cx: &mut Context<'_, Self>) {
        let count = self.rows.len();
        let top = self.list.logical_scroll_top().item_ix;
        let first = if top >= count {
            count.saturating_sub(SPAN)
        } else {
            top
        };
        self.report(first..(first + SPAN).min(count), cx);
    }

    pub(super) fn report(&mut self, seen: Range<usize>, cx: &mut Context<'_, Self>) {
        self.seen = Some(seen);
        if self.pending.is_some() {
            return;
        }
        self.pending = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            if let Err(error) = this.update(cx, |panel, cx| panel.flush(cx)) {
                tracing::debug!(%error, "the thread closed before it was read");
            }
        }));
    }

    fn flush(&mut self, cx: &mut Context<'_, Self>) {
        self.pending = None;
        let (Some(seen), Some(room)) = (self.seen.take(), self.room.clone()) else {
            return;
        };
        let count = self.rows.len();
        let shown = seen.start.saturating_sub(MARGIN).min(count)
            ..seen.end.saturating_add(MARGIN).min(count);
        let at_end = seen.end >= count;
        let items: Vec<String> = self.rows[shown]
            .iter()
            .map(|row| row.message.item.clone())
            .collect();
        self.session.update(cx, |session, cx| {
            if !items.is_empty() {
                let visible = Action::VisibleMessages {
                    room,
                    items,
                    at_end,
                };
                session.dispatch(visible, cx);
            }
            session.let_go_pictures(cx);
            let aside = session.state().aside.as_ref();
            let wants = seen.start < NEAR_START
                && aside.is_some_and(|aside| {
                    aside.ready
                        && !aside.loading_history
                        && !aside.history_start
                        && !aside.history_failed
                });
            if wants {
                session.dispatch(Action::AsideEarlier, cx);
            }
        });
    }
}
