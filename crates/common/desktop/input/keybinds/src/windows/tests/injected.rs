use selixyyap_core::keybinds::{Action, MOUSE_4, MOUSE_5};
use windows_sys::Win32::{
    Foundation::LPARAM,
    UI::WindowsAndMessaging::{
        HC_ACTION, LLKHF_EXTENDED, LLKHF_INJECTED, MSLLHOOKSTRUCT, WM_KEYDOWN, WM_KEYUP,
        WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1, XBUTTON2,
    },
};

use super::{TALK_STATE, input::key, sink, watched};
use crate::{
    matcher::Matcher,
    windows::{
        HOOKED,
        procs::{hooked_here, mouse_proc},
    },
};

#[test]
fn a_key_without_a_scan_code_is_known_by_its_virtual_key() {
    let _talk = TALK_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    hooked_here(
        Matcher::new(&[watched(Action::PushToTalk, &[0x2F])]),
        sink().0,
    );
    selixyyap_core::push_to_talk::hold(false);
    key(WM_KEYDOWN, 0, 0x56, LLKHF_INJECTED);
    assert!(selixyyap_core::push_to_talk::held());
    key(WM_KEYUP, 0, 0x56, LLKHF_INJECTED);
    assert!(!selixyyap_core::push_to_talk::held());
    hooked_here(
        Matcher::new(&[watched(Action::PushToTalk, &[0x1D])]),
        sink().0,
    );
    key(WM_KEYDOWN, 0x21D, 0xA2, 0);
    assert!(!selixyyap_core::push_to_talk::held());
    HOOKED.take();
}

#[test]
fn an_extended_key_is_its_own() {
    let _talk = TALK_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    hooked_here(
        Matcher::new(&[watched(Action::PushToTalk, &[0xE01D])]),
        sink().0,
    );
    selixyyap_core::push_to_talk::hold(false);
    key(WM_KEYDOWN, 0x1D, 0xA2, 0);
    assert!(!selixyyap_core::push_to_talk::held(), "Left Ctrl");
    key(WM_KEYUP, 0x1D, 0xA2, 0);
    key(WM_KEYDOWN, 0x1D, 0xA3, LLKHF_EXTENDED);
    assert!(selixyyap_core::push_to_talk::held());
    key(WM_KEYUP, 0x1D, 0xA3, LLKHF_EXTENDED);
    assert!(!selixyyap_core::push_to_talk::held());
    HOOKED.take();
}

#[test]
fn the_mouse_hook_hears_the_bound_side_button_go_down_and_up() {
    let _talk = TALK_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    fn event(message: u32, button: u16) {
        let details = MSLLHOOKSTRUCT {
            mouseData: u32::from(button) << 16,
            ..Default::default()
        };
        unsafe {
            mouse_proc(
                HC_ACTION as i32,
                message as usize,
                &details as *const MSLLHOOKSTRUCT as LPARAM,
            );
        }
    }

    selixyyap_core::push_to_talk::hold(false);
    hooked_here(
        Matcher::new(&[watched(Action::PushToTalk, &[MOUSE_4])]),
        sink().0,
    );
    event(WM_XBUTTONDOWN, XBUTTON2);
    assert!(!selixyyap_core::push_to_talk::held());
    event(WM_XBUTTONDOWN, XBUTTON1);
    assert!(selixyyap_core::push_to_talk::held());
    event(WM_XBUTTONUP, XBUTTON2);
    assert!(selixyyap_core::push_to_talk::held());
    event(WM_XBUTTONUP, XBUTTON1);
    assert!(!selixyyap_core::push_to_talk::held());

    hooked_here(
        Matcher::new(&[watched(Action::PushToTalk, &[MOUSE_5])]),
        sink().0,
    );
    event(WM_XBUTTONDOWN, XBUTTON2);
    assert!(selixyyap_core::push_to_talk::held());
    event(WM_XBUTTONUP, XBUTTON2);
    assert!(!selixyyap_core::push_to_talk::held());
    HOOKED.take();
}
