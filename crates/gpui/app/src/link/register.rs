use std::path::Path;

#[cfg(target_os = "linux")]
use selixyyap_desktop_register::entry;
use selixyyap_desktop_register::{autostart, protocol};

pub(super) fn refresh(root: &Path) {
    #[cfg(target_os = "linux")]
    entry::install();
    if protocol::SUPPORTED {
        protocol::refresh(root);
    }
    autostart::refresh();
}
