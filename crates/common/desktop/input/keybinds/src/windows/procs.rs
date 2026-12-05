use std::ptr;

use selixyyap_core::keybinds::{MOUSE_4, MOUSE_5};
use windows_sys::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    UI::WindowsAndMessaging::{
        CallNextHookEx, HC_ACTION, KBDLLHOOKSTRUCT, MSLLHOOKSTRUCT, WM_KEYDOWN, WM_KEYUP,
        WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1, XBUTTON2,
    },
};

#[cfg(test)]
use super::Hooked;
use super::{
    HOOKED,
    events::{event, log},
    keys::code as scan_code,
};
#[cfg(test)]
use crate::{matcher::Matcher, watcher::Sink};

pub(super) unsafe extern "system" fn proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let down = match wparam as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        if let Some(down) = down {
            let scancode = scan_code(key);
            let bound = scancode.is_some_and(|scancode| {
                HOOKED.with_borrow(|hooked| {
                    hooked
                        .as_ref()
                        .is_some_and(|hooked| hooked.matcher.bound(scancode))
                })
            });
            if down && !bound {
                log(key, scancode);
            }
            if let (Some(scancode), true) = (scancode, bound) {
                event(scancode, down, Some(key.vkCode));
            }
        }
    }
    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

pub(super) unsafe extern "system" fn mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION as i32 {
        let mouse = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
        let button = match (mouse.mouseData >> 16) as u16 {
            XBUTTON1 => Some(MOUSE_4),
            XBUTTON2 => Some(MOUSE_5),
            _ => None,
        };
        let down = match wparam as u32 {
            WM_XBUTTONDOWN => Some(true),
            WM_XBUTTONUP => Some(false),
            _ => None,
        };
        if let (Some(button), Some(down)) = (button, down) {
            event(button, down, None);
        }
    }
    unsafe { CallNextHookEx(ptr::null_mut(), code, wparam, lparam) }
}

#[cfg(test)]
pub(super) fn hooked_here(matcher: Matcher, sink: Sink) {
    HOOKED.set(Some(Hooked {
        matcher,
        sink,
        timer: 0,
        seen: Vec::new(),
        virtual_keys: Vec::new(),
        logged: 0,
    }));
}
