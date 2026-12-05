use windows_sys::{
    Win32::{
        Foundation::HWND,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Shell::{
                NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DestroyIcon, DestroyWindow, GetSystemMetrics, RegisterClassW,
                RegisterWindowMessageW, SM_CXSMICON, WNDCLASSW, WS_OVERLAPPED,
            },
        },
    },
    w,
};

use super::{
    ICON, ICON_MESSAGE, Icon, TASKBAR_CREATED,
    procedure::procedure,
    shell::{icon, notify},
};
use crate::{Chosen, Shown};

pub struct Tray {
    window: HWND,
}

impl Tray {
    pub fn start(chosen: Chosen) -> Option<Self> {
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let class = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                lpszClassName: w!("SelixyYapTray"),
                ..std::mem::zeroed()
            };
            RegisterClassW(&class);
            let window = CreateWindowExW(
                0,
                w!("SelixyYapTray"),
                w!("SelixyYap"),
                WS_OVERLAPPED,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if window.is_null() {
                tracing::warn!("could not make the tray icon's window");
                return None;
            }
            TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
            let size = GetSystemMetrics(SM_CXSMICON).clamp(16, 256) as u32;
            let icons = [icon(size, false), icon(size, true)];
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: window,
                uID: 1,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: ICON_MESSAGE,
                hIcon: icons[0],
                ..std::mem::zeroed()
            };
            for (place, unit) in data.szTip.iter_mut().zip("SelixyYap".encode_utf16()) {
                *place = unit;
            }
            let added = notify(NIM_ADD, &data);
            if !added {
                tracing::info!("no notification area; closing the window quits SelixyYap");
            }
            ICON.set(Some(Icon {
                data,
                added,
                icons,
                shown: Shown::default(),
                chosen,
            }));
            Some(Self { window })
        }
    }

    pub fn available(&self) -> bool {
        ICON.with_borrow(|icon| icon.as_ref().is_some_and(|icon| icon.added))
    }

    pub fn show(&self, shown: Shown) {
        let data = ICON.with_borrow_mut(|icon| {
            let icon = icon.as_mut()?;
            icon.shown = shown;
            icon.data.hIcon = icon.icons[usize::from(shown.unread)];
            Some(icon.data)
        });
        if let Some(data) = data {
            notify(NIM_MODIFY, &data);
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        if let Some(icon) = ICON.take() {
            notify(NIM_DELETE, &icon.data);
            for picture in icon.icons {
                unsafe { DestroyIcon(picture) };
            }
        }
        unsafe { DestroyWindow(self.window) };
    }
}
