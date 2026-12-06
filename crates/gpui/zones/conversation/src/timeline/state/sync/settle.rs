use std::time::Instant;

use gpui::{Context, ListOffset, Pixels, Window, px};
use selixyyap_chat::DIVIDER_HEIGHT;
use selixyyap_gpui_kit::metrics;

use crate::timeline::{
    Timeline,
    model::{EDGE_HEIGHT, Edge, Row},
};

const JUMP_LIFT: f32 = 8.0;
const JUMP_MARGIN: f32 = 16.0;

fn lead(row: &Row) -> f32 {
    let edge = match row.above {
        Some(Edge::Start) | None => 0.0,
        Some(_) => EDGE_HEIGHT,
    };
    let divider = if row.day || row.unread {
        DIVIDER_HEIGHT
    } else {
        0.0
    };
    let message = &row.message;
    let spaced = !row.grouped || message.reply.is_some() || message.used.is_some();
    edge + divider + if spaced { metrics::GROUP_SPACING } else { 0.0 }
}

fn trail(row: &Row) -> f32 {
    if row.below.is_some() { EDGE_HEIGHT } else { 0.0 }
}

impl Timeline {
    fn distance(&self, index: usize) -> Option<Pixels> {
        let bounds = self.list.measured_bounds_for_item(index)?;
        let row = &self.rows[index];
        let height = bounds.size.height - px(lead(row) + trail(row));
        let view = self.list.viewport_bounds();
        let goal = ((view.size.height - height) / 2.0 + px(JUMP_LIFT)).max(px(JUMP_MARGIN));
        Some(bounds.top() + px(lead(row)) - view.top() - goal)
    }

    pub(in crate::timeline) fn settle(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) {
        let Some(anchor) = self.anchor.as_ref() else {
            return;
        };
        let place = self.rows.iter().position(|row| row.message.item == anchor.item);
        let now = self.list.logical_scroll_top();
        let kept =
            now.item_ix == anchor.top.item_ix && now.offset_in_item == anchor.top.offset_in_item;
        let (Some(index), true) = (place, kept) else {
            self.anchor = None;
            return;
        };
        let off = self.distance(index);
        let Some(anchor) = self.anchor.as_mut() else {
            return;
        };
        let Some(off) = off else {
            if anchor.glide.take().is_some() {
                self.list.scroll_to(ListOffset {
                    item_ix: index,
                    offset_in_item: px(0.0),
                });
                anchor.top = self.list.logical_scroll_top();
                cx.notify();
            }
            return;
        };
        if let Some(glide) = anchor.glide.as_mut() {
            if let Some(rest) = glide.advance(off / px(1.0), Instant::now()) {
                self.list.scroll_by(off - px(rest));
                anchor.top = self.list.logical_scroll_top();
                window.request_animation_frame();
                return;
            }
            anchor.glide = None;
        }
        if off.abs() < px(0.5) || anchor.tried == Some(off) {
            return;
        }
        anchor.tried = Some(off);
        self.list.scroll_by(off);
        anchor.top = self.list.logical_scroll_top();
        cx.notify();
    }
}
