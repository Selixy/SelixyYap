use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use selixyyap_core::keybinds::{Action, MOUSE_4};
use windows_sys::Win32::UI::WindowsAndMessaging::{XBUTTON1, XBUTTON2};

use super::{
    TALK_STATE,
    input::{send, send_mouse},
    sink, wait_held, watched,
};
use crate::{matcher::Matcher, windows::Hook};

#[test]
#[ignore = "clicks the desktop's side buttons"]
fn the_installed_mouse_hook_hears_mouse_4_go_down_and_up() {
    let _talk = TALK_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let hook = Hook::start(
        Matcher::new(&[watched(Action::PushToTalk, &[MOUSE_4])]),
        sink().0,
        Arc::new(|_| {}),
    )
    .expect("no hook");
    send_mouse(XBUTTON1, false);
    wait_held(true);
    send_mouse(XBUTTON1, true);
    wait_held(false);
    send_mouse(XBUTTON2, false);
    send_mouse(XBUTTON2, true);
    std::thread::sleep(Duration::from_millis(100));
    assert!(!selixyyap_core::push_to_talk::held());
    drop(hook);
}

#[test]
#[ignore = "types into the desktop"]
fn the_hook_hears_the_keys_go_down_and_up() {
    let _talk = TALK_STATE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let (sink, toggles) = sink();
    let hook = Hook::start(
        Matcher::new(&[
            watched(Action::PushToTalk, &[0x2F]),
            watched(Action::ToggleMute, &[0x1D, 0x32]),
        ]),
        sink,
        Arc::new(|_| {}),
    )
    .expect("no hook");
    send(0x2F, false);
    wait_held(true);
    send(0x2F, true);
    wait_held(false);
    send(0x30, false);
    send(0x30, true);
    std::thread::sleep(Duration::from_millis(100));
    assert!(!selixyyap_core::push_to_talk::held());
    send(0x1D, false);
    send(0x32, false);
    send(0x32, false);
    send(0x32, true);
    send(0x1D, true);
    let until = Instant::now() + Duration::from_secs(2);
    while toggles.lock().unwrap().is_empty() {
        assert!(Instant::now() < until, "Ctrl+M didn't toggle");
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(*toggles.lock().unwrap(), [Action::ToggleMute]);
    drop(hook);
}
