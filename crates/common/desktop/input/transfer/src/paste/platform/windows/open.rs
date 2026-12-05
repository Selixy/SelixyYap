use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};

use windows_sys::Win32::{
    System::{
        DataExchange::{
            CloseClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardFormatNameW,
            OpenClipboard,
        },
        Memory::{GlobalLock, GlobalSize},
    },
    UI::Shell::DragQueryFileW,
};

use super::{CF_HDROP, locked::Locked};

pub(super) struct Open;

impl Open {
    pub(super) fn new() -> Option<Self> {
        for _ in 0..10 {
            if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
                return Some(Self);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        None
    }

    pub(super) fn formats(&self) -> Vec<(u32, Option<String>)> {
        let mut formats = Vec::new();
        let mut format = 0;
        loop {
            format = unsafe { EnumClipboardFormats(format) };
            if format == 0 {
                return formats;
            }
            let mut name = [0u16; 128];
            let length =
                unsafe { GetClipboardFormatNameW(format, name.as_mut_ptr(), name.len() as i32) };
            let name = (length > 0).then(|| String::from_utf16_lossy(&name[..length as usize]));
            formats.push((format, name));
        }
    }

    pub(super) fn files(&self) -> Option<Vec<PathBuf>> {
        let list = unsafe { GetClipboardData(CF_HDROP) };
        if list.is_null() {
            return None;
        }
        let count = unsafe { DragQueryFileW(list, u32::MAX, std::ptr::null_mut(), 0) };
        let files = (0..count)
            .filter_map(|index| {
                let length =
                    unsafe { DragQueryFileW(list, index, std::ptr::null_mut(), 0) } as usize;
                let mut path = vec![0u16; length + 1];
                let copied =
                    unsafe { DragQueryFileW(list, index, path.as_mut_ptr(), path.len() as u32) }
                        as usize;
                (copied > 0).then(|| PathBuf::from(OsString::from_wide(&path[..copied])))
            })
            .filter(|path| path.is_file())
            .collect();
        Some(files)
    }

    pub(super) fn data(&self, format: u32) -> Option<Locked<'_>> {
        let handle = unsafe { GetClipboardData(format) };
        if handle.is_null() {
            return None;
        }
        let start = unsafe { GlobalLock(handle) };
        if start.is_null() {
            return None;
        }
        let length = unsafe { GlobalSize(handle) };
        Some(Locked {
            handle,
            bytes: unsafe { std::slice::from_raw_parts(start.cast(), length) },
        })
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}
