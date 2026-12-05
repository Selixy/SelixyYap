use gpui::{ListScrollEvent, ListState};

const NEAR: usize = 3;

pub fn near_end(event: &ListScrollEvent) -> bool {
    event.visible_range.end + NEAR >= event.count
}

pub fn refill(list: &ListState, count: usize, keep: bool) {
    let top = list.logical_scroll_top();
    list.reset(count);
    if keep {
        list.scroll_to(top);
    }
}
