mod handle;
mod model;
#[cfg(not(any(target_os = "linux", windows)))]
mod none;

pub use handle::*;
pub use model::*;

#[cfg(target_os = "linux")]
use crate::linux as platform;
#[cfg(windows)]
use crate::windows as platform;
#[cfg(not(any(target_os = "linux", windows)))]
use none as platform;
