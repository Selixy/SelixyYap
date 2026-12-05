mod combos;
mod endings;
mod holds;

use selixyyap_core::keybinds::{Action, Key, Shortcut, Watched};

use super::Matcher;

fn key(scancode: u32, name: &str) -> Key {
    Key {
        scancode,
        name: name.into(),
        trigger: Some(name.to_lowercase()),
    }
}

pub(crate) fn watched(action: Action, keys: &[u32]) -> Watched {
    Watched {
        id: String::new(),
        action,
        keys: Shortcut::new(
            keys.iter()
                .map(|&code| key(code, &format!("{code}")))
                .collect(),
        )
        .unwrap(),
    }
}

fn run(watched: &[Watched], events: &[(u32, bool)]) -> Vec<(Action, bool)> {
    let mut matcher = Matcher::new(watched);
    let mut done = Vec::new();
    for &(code, down) in events {
        matcher.key(code, down, &mut |action, down| done.push((action, down)));
    }
    done
}

const V: u32 = 47;
const M: u32 = 50;
const D: u32 = 32;
#[cfg(target_os = "linux")]
const LEFT_CTRL: u32 = 29;
#[cfg(target_os = "linux")]
const RIGHT_CTRL: u32 = 97;
#[cfg(target_os = "linux")]
const SHIFT: u32 = 42;
#[cfg(windows)]
const LEFT_CTRL: u32 = 0x1D;
#[cfg(windows)]
const RIGHT_CTRL: u32 = 0xE01D;
#[cfg(windows)]
const SHIFT: u32 = 0x2A;
