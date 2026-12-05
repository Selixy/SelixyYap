#[cfg(target_os = "linux")]
mod linux;
mod matcher;
mod watcher;
#[cfg(windows)]
mod windows;

pub use selixyyap_core::keybinds::*;
pub use watcher::*;
