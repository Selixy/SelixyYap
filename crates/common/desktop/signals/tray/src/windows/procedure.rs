use selixyyap_core::i18n::tr;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    UI::{
        Shell::NIM_ADD,
        WindowsAndMessaging::{
            AppendMenuW, CreatePopupMenu, DefWindowProcW, DestroyMenu, GetCursorPos, MF_SEPARATOR,
            MF_STRING, PostMessageW, SetForegroundWindow, SetMenuDefaultItem, TPM_NONOTIFY,
            TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_CONTEXTMENU, WM_LBUTTONUP, WM_NULL,
            WM_RBUTTONUP,
        },
    },
};

use super::{
    DISCONNECT, ICON, ICON_MESSAGE, NIN_KEYSELECT, NIN_SELECT, OPEN, QUIT, TASKBAR_CREATED,
    shell::{notify, wide},
};
use crate::Choice;

pub(super) unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == ICON_MESSAGE {
        match lparam as u32 {
            WM_LBUTTONUP | NIN_SELECT | NIN_KEYSELECT => choose(Choice::Open),
            WM_RBUTTONUP | WM_CONTEXTMENU => menu(window),
            _ => {}
        }
        return 0;
    }
    if message == TASKBAR_CREATED.get() && message != 0 {
        if let Some(data) = ICON.with_borrow(|icon| icon.as_ref().map(|icon| icon.data)) {
            let added = notify(NIM_ADD, &data);
            ICON.with_borrow_mut(|icon| {
                if let Some(icon) = icon {
                    icon.added = added;
                }
            });
        }
        choose(Choice::Available);
        return 0;
    }
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn choose(choice: Choice) {
    if let Some(chosen) = ICON.with_borrow(|icon| icon.as_ref().map(|icon| icon.chosen.clone())) {
        chosen(choice);
    }
}

fn menu(window: HWND) {
    let call = ICON.with_borrow(|icon| icon.as_ref().is_some_and(|icon| icon.shown.call));
    let picked = unsafe {
        let menu = CreatePopupMenu();
        AppendMenuW(menu, MF_STRING, OPEN, wide(tr("Open SelixyYap")).as_ptr());
        if call {
            AppendMenuW(menu, MF_STRING, DISCONNECT, wide(tr("Disconnect")).as_ptr());
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, QUIT, wide(tr("Quit")).as_ptr());
        SetMenuDefaultItem(menu, OPEN as u32, 0);
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        SetForegroundWindow(window);
        let picked = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            at.x,
            at.y,
            0,
            window,
            std::ptr::null(),
        );
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(menu);
        picked as usize
    };
    match picked {
        OPEN => choose(Choice::Open),
        DISCONNECT => choose(Choice::Disconnect),
        QUIT => choose(Choice::Quit),
        _ => {}
    }
}
