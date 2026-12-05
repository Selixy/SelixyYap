mod pointer;
#[cfg(target_os = "linux")]
pub mod wayland;

pub use pointer::*;
