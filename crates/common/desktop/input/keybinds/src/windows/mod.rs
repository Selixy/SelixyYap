mod events;
mod hook;
mod keys;
mod procs;
#[cfg(test)]
mod tests;

pub(crate) use hook::*;

use std::cell::RefCell;

use crate::{matcher::Matcher, watcher::Sink};

const CHECK_EVERY: u32 = 250;
const LOGGED: u32 = 32;

struct Hooked {
    matcher: Matcher,
    sink: Sink,
    timer: usize,
    seen: Vec<(u32, u32)>,
    virtual_keys: Vec<u32>,
    logged: u32,
}

thread_local! {
    static HOOKED: RefCell<Option<Hooked>> = const { RefCell::new(None) };
}
