use gpui::{ListOffset, ListState};

use super::Row;

pub fn follow(list: &ListState, old: &[Row], new: &[Row]) {
    if old.is_empty() || list.item_count() != old.len() {
        list.reset(new.len());
        return;
    }
    let pairs = old.iter().zip(new);
    let kept = pairs.take_while(|(old, new)| old == new).count();
    if kept == old.len() && kept == new.len() {
        return;
    }
    let ends = old[kept..].iter().rev().zip(new[kept..].iter().rev());
    let tail = ends.take_while(|(old, new)| old == new).count();
    let top = list.logical_scroll_top();
    list.splice(kept..old.len() - tail, new.len() - kept - tail);
    let held = old.get(top.item_ix).and_then(|held| {
        let item = &held.message.item;
        new.iter().position(|row| &row.message.item == item)
    });
    if let Some(item_ix) = held {
        list.scroll_to(ListOffset {
            item_ix,
            offset_in_item: top.offset_in_item,
        });
    }
}
