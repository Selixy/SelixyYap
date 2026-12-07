use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

use crate::emoji::find_emojis;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

#[allow(unsafe_code, reason = "a counting allocator is only written in unsafe")]
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[test]
fn a_text_without_emoji_allocates_nothing() {
    let texts = [
        "general",
        "Messages privés",
        "L’été à côté… « déjà » — 14 h",
    ];
    let before = ALLOCATIONS.with(Cell::get);
    for text in texts {
        assert!(find_emojis(text, &[]).is_empty());
    }
    assert_eq!(ALLOCATIONS.with(Cell::get), before);
}
