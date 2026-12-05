use std::{
    cell::Cell,
    sync::{Mutex, MutexGuard, PoisonError},
};

static VOLUMES: Mutex<()> = Mutex::new(());

thread_local! {
    static HOLDING: Cell<bool> = const { Cell::new(false) };
}

fn lock() -> MutexGuard<'static, ()> {
    VOLUMES.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn unless_held() -> Option<MutexGuard<'static, ()>> {
    (!HOLDING.get()).then(lock)
}

pub struct Held(#[allow(dead_code, reason = "held for its drop")] MutexGuard<'static, ()>);

impl Drop for Held {
    fn drop(&mut self) {
        HOLDING.set(false);
    }
}

pub fn hold_volumes() -> Held {
    let held = Held(lock());
    HOLDING.set(true);
    held
}
