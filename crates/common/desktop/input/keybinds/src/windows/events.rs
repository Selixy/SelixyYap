use std::ptr;

use windows_sys::Win32::UI::WindowsAndMessaging::{
    KBDLLHOOKSTRUCT, KillTimer, LLKHF_INJECTED, SetTimer,
};

use super::{CHECK_EVERY, HOOKED, Hooked, LOGGED, keys::key_down};
use crate::matcher::Matcher;

pub(super) fn event(code: u32, down: bool, virtual_key: Option<u32>) {
    HOOKED.with_borrow_mut(|hooked| {
        let Some(Hooked {
            matcher,
            sink,
            timer,
            seen,
            ..
        }) = hooked.as_mut()
        else {
            return;
        };
        let out = &mut |action, down| sink.act(action, down);
        if down {
            if matcher.is_held(code) && !key_down(seen, code) {
                matcher.key(code, false, out);
            }
            if let Some(virtual_key) = virtual_key {
                match seen.iter_mut().find(|(seen, _)| *seen == code) {
                    Some(entry) => entry.1 = virtual_key,
                    None => seen.push((code, virtual_key)),
                }
            }
            matcher.resync(Some(code), |code| key_down(seen, code), out);
        }
        matcher.key(code, down, out);
        timing(matcher, timer);
    });
}

fn timing(matcher: &Matcher, timer: &mut usize) {
    unsafe {
        if matcher.holding() && *timer == 0 {
            *timer = SetTimer(ptr::null_mut(), 0, CHECK_EVERY, None);
        } else if !matcher.holding() && *timer != 0 {
            KillTimer(ptr::null_mut(), *timer);
            *timer = 0;
        }
    }
}

pub(super) fn check_held() {
    HOOKED.with_borrow_mut(|hooked| {
        let Some(Hooked {
            matcher,
            sink,
            timer,
            seen,
            ..
        }) = hooked.as_mut()
        else {
            return;
        };
        matcher.resync(None, |code| key_down(seen, code), &mut |action, down| {
            sink.act(action, down)
        });
        timing(matcher, timer);
    });
}

pub(super) fn log(key: &KBDLLHOOKSTRUCT, code: Option<u32>) {
    HOOKED.with_borrow_mut(|hooked| {
        let Some(hooked) = hooked.as_mut() else {
            return;
        };
        let suspect = key.scanCode == 0 || hooked.virtual_keys.contains(&key.vkCode);
        if hooked.logged >= LOGGED || !suspect || !tracing::enabled!(tracing::Level::DEBUG) {
            return;
        }
        hooked.logged += 1;
        tracing::debug!(
            scan = key.scanCode,
            virtual_key = key.vkCode,
            flags = key.flags,
            injected = key.flags & LLKHF_INJECTED != 0,
            ?code,
            "keybind hook heard a key"
        );
    });
}
