use std::path::{Path, PathBuf};

use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Threading::{CreateEventW, SetEvent},
};

use super::name::name;
use crate::listen::queue::clear_link_queue;

pub(crate) struct Listener {
    pub(super) event: usize,
    pub(super) stop: usize,
    pub(super) root: PathBuf,
    pub(super) listening: bool,
}

impl Listener {
    pub(crate) fn bind(root: &Path) -> Option<Self> {
        clear_link_queue(root);
        let (event, stop) = unsafe {
            (
                CreateEventW(std::ptr::null(), 0, 0, name(root).as_ptr()),
                CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()),
            )
        };
        if event.is_null() || stop.is_null() {
            tracing::warn!(
                error = %std::io::Error::last_os_error(),
                "starting SelixyYap again can't show this window"
            );
            unsafe {
                if !event.is_null() {
                    CloseHandle(event);
                }
                if !stop.is_null() {
                    CloseHandle(stop);
                }
            }
            return None;
        }
        Some(Self {
            event: event as usize,
            stop: stop as usize,
            root: root.to_owned(),
            listening: false,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        unsafe {
            if self.listening {
                SetEvent(self.stop as HANDLE);
            } else {
                CloseHandle(self.event as HANDLE);
                CloseHandle(self.stop as HANDLE);
            }
        }
    }
}
