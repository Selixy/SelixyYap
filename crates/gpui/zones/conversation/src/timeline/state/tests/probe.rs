//! Gestures and checks on the list position.
//! Shared by the cases.

use gpui::{
    ListOffset, ListState, ScrollDelta, ScrollWheelEvent, VisualTestContext, point, px,
};

pub(super) fn swipe_up(cx: &mut VisualTestContext, dy: f32) {
    cx.simulate_event(ScrollWheelEvent {
        position: point(px(1.0), px(1.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(dy))),
        ..Default::default()
    });
}

pub(super) fn at(state: &ListState, item_ix: usize, offset: f32) {
    let top = state.logical_scroll_top();
    assert_eq!(top.item_ix, item_ix);
    assert!((f32::from(top.offset_in_item) - offset).abs() < 1e-3);
}

pub(super) fn go(state: &ListState, item_ix: usize, offset: f32) {
    state.scroll_to(ListOffset {
        item_ix,
        offset_in_item: px(offset),
    });
}

