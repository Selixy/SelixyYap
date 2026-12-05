use windows_sys::Win32::{
    Foundation::LPARAM,
    UI::{
        Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP,
            KEYEVENTF_SCANCODE, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, SendInput,
        },
        WindowsAndMessaging::{HC_ACTION, KBDLLHOOKSTRUCT},
    },
};

use crate::windows::procs::proc;

pub(super) fn send(scancode: u16, up: bool) {
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: 0,
                wScan: scancode,
                dwFlags: KEYEVENTF_SCANCODE | if up { KEYEVENTF_KEYUP } else { 0 },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1);
}

pub(super) fn send_mouse(button: u16, up: bool) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: u32::from(button),
                dwFlags: if up {
                    MOUSEEVENTF_XUP
                } else {
                    MOUSEEVENTF_XDOWN
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1);
}

pub(super) fn key(message: u32, scan: u32, virtual_key: u32, flags: u32) {
    let details = KBDLLHOOKSTRUCT {
        vkCode: virtual_key,
        scanCode: scan,
        flags,
        ..Default::default()
    };
    unsafe {
        proc(
            HC_ACTION as i32,
            message as usize,
            &details as *const KBDLLHOOKSTRUCT as LPARAM,
        );
    }
}
