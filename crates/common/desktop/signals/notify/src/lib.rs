#[cfg(target_os = "linux")]
mod linux;
mod notifier;
mod picture;
#[cfg(windows)]
mod windows;

pub use notifier::*;
