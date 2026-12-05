mod portal;
mod x11;

use std::{
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use selixyyap_core::keybinds::{Action, Key, Shortcut, Watched};

use crate::watcher::{Sink, Toggled};

fn wait_held(held: bool) {
    let until = Instant::now() + Duration::from_secs(2);
    while selixyyap_core::push_to_talk::held() != held {
        assert!(Instant::now() < until, "the key wasn't held: {held}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn watched(id: &str, action: Action, keys: &[(u32, &str)]) -> Watched {
    Watched {
        id: id.into(),
        action,
        keys: Shortcut::new(
            keys.iter()
                .map(|&(scancode, trigger)| Key {
                    scancode,
                    name: trigger.to_uppercase(),
                    trigger: Some(trigger.into()),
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
