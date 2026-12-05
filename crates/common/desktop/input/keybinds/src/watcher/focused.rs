use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use selixyyap_core::keybinds::Status;

use super::Sink;
use crate::matcher::Matcher;

pub(crate) type Report = Arc<dyn Fn(Status) + Send + Sync>;

pub(crate) static FOCUSED: Mutex<Option<(Matcher, Sink)>> = Mutex::new(None);

pub(crate) fn focused() -> std::sync::MutexGuard<'static, Option<(Matcher, Sink)>> {
    FOCUSED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(crate) static FOCUSED_ON: AtomicBool = AtomicBool::new(false);

pub fn window_key(scancode: Option<u32>, pressed: bool) {
    if !FOCUSED_ON.load(Ordering::Relaxed) {
        return;
    }
    let mut focused = focused();
    let Some((matcher, sink)) = focused.as_mut() else {
        return;
    };
    let out = &mut |action, down| sink.act(action, down);
    match scancode {
        Some(code) => matcher.key(code, pressed, out),
        None => matcher.release_all(out),
    }
}
