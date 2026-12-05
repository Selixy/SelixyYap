mod handle;
mod procedure;
mod shell;

pub use handle::*;

use std::cell::{Cell, RefCell};

use windows_sys::Win32::UI::{
    Shell::NOTIFYICONDATAW,
    WindowsAndMessaging::{HICON, WM_APP, WM_USER},
};

use crate::{Chosen, Shown};

const ICON_MESSAGE: u32 = WM_APP + 1;
const NIN_SELECT: u32 = WM_USER;
const NIN_KEYSELECT: u32 = WM_USER + 1;
const OPEN: usize = 1;
const DISCONNECT: usize = 2;
const QUIT: usize = 3;

thread_local! {
    static ICON: RefCell<Option<Icon>> = const { RefCell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

struct Icon {
    data: NOTIFYICONDATAW,
    added: bool,
    icons: [HICON; 2],
    shown: Shown,
    chosen: Chosen,
}
