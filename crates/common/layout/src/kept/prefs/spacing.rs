use std::sync::atomic::{AtomicU32, Ordering};

use crate::Prefs;

pub static GROUP_GAP_CHOSEN: AtomicU32 = AtomicU32::new(0);
pub const NOT_CHOSEN: u32 = u32::MAX;

pub fn set_group_gap(pixels: Option<i32>) {
    let stored = pixels.map_or(NOT_CHOSEN, |pixels| pixels.max(0) as u32 + 1);
    GROUP_GAP_CHOSEN.store(stored, Ordering::Relaxed);
}

impl Prefs {
    pub fn apply_spacing(&self) {
        set_group_gap(self.message_group_spacing);
    }
}
