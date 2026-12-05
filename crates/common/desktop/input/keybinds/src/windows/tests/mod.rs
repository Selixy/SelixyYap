mod desktop;
mod injected;
mod input;

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use selixyyap_core::keybinds::{Action, Key, Shortcut, Watched};

use crate::watcher::{Sink, Toggled};

static TALK_STATE: Mutex<()> = Mutex::new(());

fn watched(action: Action, codes: &[u32]) -> Watched {
    Watched {
        id: String::new(),
        action,
        keys: Shortcut::new(
            codes
                .iter()
                .map(|&scancode| Key {
                    scancode,
                    name: format!("{scancode:#x}"),
                    trigger: None,
                })
                .collect(),
        )
        .unwrap(),
    }
}

fn sink() -> (Sink, Arc<Mutex<Vec<Action>>>) {
    let toggles = Arc::new(Mutex::new(Vec::new()));
    let heard = toggles.clone();
    let toggled: Toggled = Arc::new(move |action| heard.lock().unwrap().push(action));
    (Sink { toggled }, toggles)
}

fn wait_held(held: bool) {
    let until = Instant::now() + Duration::from_secs(2);
    while selixyyap_core::push_to_talk::held() != held {
        assert!(Instant::now() < until, "the key wasn't held: {held}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
