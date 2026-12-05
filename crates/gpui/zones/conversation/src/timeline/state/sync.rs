use std::rc::Rc;

use gpui::{Context, Entity, ListOffset, px};
use selixyyap_gpui_session::Session;

use super::Timeline;
use crate::{
    conversation::common::Paint,
    timeline::model::{EDGE_HEIGHT, Marks, Row, rows, splices},
};

const JUMP_CONTEXT: usize = 2;

impl Timeline {
    pub(super) fn sync(&mut self, session: Entity<Session>, cx: &mut Context<'_, Self>) {
        let state = session.read(cx).state();
        let marks = Marks::of(state);
        let paint = Paint::of(state, &self.pictures);
        let moved = marks != *self.marks || !Row::shows(&self.rows, &state.messages);
        let next = moved.then(|| rows(&state.messages, &marks));
        let jump = state.jump.clone();
        let unread = state.unread_jump;
        if !paint.same_places(&self.paint) {
            self.context = None;
        }
        let repaint = paint != self.paint;
        self.paint = paint;
        if let Some(next) = next {
            if marks.room != self.marks.room {
                self.select.clear(cx);
            }
            self.apply(marks, next);
        }
        let followed = self.follow(jump, unread);
        if moved {
            self.sync_select(cx);
        }
        if moved || followed {
            self.report_current(cx);
        }
        if moved || repaint || followed {
            cx.notify();
        }
    }

    fn apply(&mut self, marks: Marks, next: Rc<[Row]>) {
        let present = self.to_present && !marks.detached;
        if present || marks.room != self.marks.room {
            self.list.reset(next.len());
            self.to_present = false;
        } else {
            let top = self.list.logical_scroll_top();
            let changes = splices(&self.rows, &next, Row::same_item);
            let anchored = !changes.is_empty();
            for (range, count) in changes {
                self.list.splice(range, count);
            }
            if let Some(held) = self.rows.get(top.item_ix).filter(|_| anchored) {
                self.hold(held, top, &next);
            }
        }
        self.marks = Rc::new(marks);
        self.rows = next;
    }

    fn hold(&self, held: &Row, top: ListOffset, next: &[Row]) {
        let Some(item_ix) = next.iter().position(|row| row.same_item(held)) else {
            return;
        };
        let lost = held.above.is_some() && next[item_ix].above.is_none();
        let shift = px(if lost { EDGE_HEIGHT } else { 0.0 });
        let target = ListOffset {
            item_ix,
            offset_in_item: (top.offset_in_item - shift).max(px(0.0)),
        };
        let current = self.list.logical_scroll_top();
        if current.item_ix != target.item_ix || current.offset_in_item != target.offset_in_item {
            self.list.scroll_to(target);
        }
    }

    fn follow(&mut self, jump: Option<(String, u64)>, unread: u64) -> bool {
        let place = |item: &str| self.rows.iter().position(|row| row.message.item == item);
        let mut target = None;
        if unread != self.unread_jumped
            && let Some(found) = self.marks.first_unread.as_deref().and_then(place)
        {
            self.unread_jumped = unread;
            target = Some(found);
        }
        if jump != self.jumped
            && let Some(found) = jump.as_ref().and_then(|(item, _)| place(item))
        {
            self.jumped = jump;
            target = Some(found.saturating_sub(JUMP_CONTEXT));
        }
        if let Some(item_ix) = target {
            self.list.scroll_to(ListOffset {
                item_ix,
                offset_in_item: px(0.0),
            });
        }
        target.is_some()
    }
}
