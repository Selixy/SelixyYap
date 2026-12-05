mod api;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(windows, target_os = "linux")))]
mod none;
#[cfg(windows)]
mod windows;

pub use api::*;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(not(any(windows, target_os = "linux")))]
use none as platform;
#[cfg(windows)]
use windows as platform;
#[cfg(windows)]
pub use windows::set_string;
