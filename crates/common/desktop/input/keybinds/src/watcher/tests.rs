use std::sync::{Arc, Mutex, atomic::Ordering};

use selixyyap_core::keybinds::Action;

use super::{FOCUSED_ON, Sink, Toggled, focused, window_key};
use crate::matcher::{Matcher, tests::watched};

const V: u32 = 47;
const M: u32 = 50;

#[test]
fn the_windows_own_keys_run_keybinds_only_while_no_global_key_works() {
    let toggles = Arc::new(Mutex::new(Vec::new()));
    let heard = toggles.clone();
    let toggled: Toggled = Arc::new(move |action| heard.lock().unwrap().push(action));
    *focused() = Some((
        Matcher::new(&[watched(Action::ToggleMute, &[M])]),
        Sink { toggled },
    ));
    window_key(Some(M), true);
    window_key(Some(M), false);
    assert!(toggles.lock().unwrap().is_empty(), "a global key works");
    FOCUSED_ON.store(true, Ordering::Relaxed);
    window_key(Some(V), true);
    window_key(Some(V), false);
    assert!(toggles.lock().unwrap().is_empty(), "another key");
    window_key(Some(M), true);
    window_key(None, false);
    window_key(Some(M), true);
    assert_eq!(
        *toggles.lock().unwrap(),
        [Action::ToggleMute, Action::ToggleMute],
        "the focus going let the key go"
    );
    FOCUSED_ON.store(false, Ordering::Relaxed);
    focused().take();
}
