use std::path::Path;

use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::Threading::{EVENT_MODIFY_STATE, OpenEventW, SetEvent},
    UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
};

use super::name::name;
use crate::{claim::Launch, listen::queue::queue_link};

pub(crate) fn ask(root: &Path, launch: &Launch) -> std::io::Result<()> {
    unsafe {
        let event = OpenEventW(EVENT_MODIFY_STATE, 0, name(root).as_ptr());
        if event.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        if let Some(link) = launch.link.as_deref()
            && let Err(error) = queue_link(root, link)
        {
            CloseHandle(event);
            return Err(error);
        }
        AllowSetForegroundWindow(ASFW_ANY);
        let set = SetEvent(event);
        CloseHandle(event);
        if set == 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}
