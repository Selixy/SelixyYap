use windows_sys::Win32::{
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Shell::{NOTIFY_ICON_MESSAGE, NOTIFYICONDATAW, Shell_NotifyIconW},
        WindowsAndMessaging::{CreateIcon, HICON},
    },
};

use crate::logo::logo;

pub(super) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(super) fn notify(message: NOTIFY_ICON_MESSAGE, data: &NOTIFYICONDATAW) -> bool {
    unsafe { Shell_NotifyIconW(message, data) != 0 }
}

pub(super) fn icon(size: u32, unread: bool) -> HICON {
    let Some(pixels) = logo(size, unread) else {
        return std::ptr::null_mut();
    };
    let colour: Vec<u8> = pixels
        .pixels
        .chunks_exact(4)
        .flat_map(|pixel| [pixel[2], pixel[1], pixel[0], pixel[3]])
        .collect();
    let (width, height) = (pixels.width, pixels.height);
    let mask = vec![0u8; width.div_ceil(16) as usize * 2 * height as usize];
    unsafe {
        CreateIcon(
            GetModuleHandleW(std::ptr::null()),
            width as i32,
            height as i32,
            1,
            32,
            mask.as_ptr(),
            colour.as_ptr(),
        )
    }
}
