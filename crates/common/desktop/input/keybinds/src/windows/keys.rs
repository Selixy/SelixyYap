use std::ptr;

use selixyyap_core::keybinds::{MOUSE_4, MOUSE_5};
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::{
        GetAsyncKeyState, GetKeyboardLayout, MAPVK_VK_TO_VSC_EX, MapVirtualKeyExW, VK_XBUTTON1,
        VK_XBUTTON2,
    },
    WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, KBDLLHOOKSTRUCT, LLKHF_EXTENDED,
    },
};
use winit::{keyboard::PhysicalKey, platform::scancode::PhysicalKeyExtScancode};

pub(super) fn code(key: &KBDLLHOOKSTRUCT) -> Option<u32> {
    if key.scanCode > 0xFF {
        return None;
    }
    let scancode = if key.scanCode == 0 {
        unsafe {
            let thread = GetWindowThreadProcessId(GetForegroundWindow(), ptr::null_mut());
            MapVirtualKeyExW(key.vkCode, MAPVK_VK_TO_VSC_EX, GetKeyboardLayout(thread))
        }
    } else if key.flags & LLKHF_EXTENDED != 0 {
        key.scanCode | 0xE000
    } else {
        key.scanCode
    };
    (scancode != 0).then(|| {
        PhysicalKey::from_scancode(scancode)
            .to_scancode()
            .unwrap_or(scancode)
    })
}

pub(super) fn key_down(seen: &[(u32, u32)], code: u32) -> bool {
    let virtual_key = match code {
        MOUSE_4 => u32::from(VK_XBUTTON1),
        MOUSE_5 => u32::from(VK_XBUTTON2),
        _ => match seen.iter().find(|&&(seen, _)| seen == code) {
            Some(&(_, virtual_key)) => virtual_key,
            None => return true,
        },
    };
    unsafe { GetAsyncKeyState(virtual_key as i32) as u16 & 0x8000 != 0 }
}
