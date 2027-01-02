mod messenger;
mod registry;
#[cfg(any(test, feature = "stand-ins"))]
pub mod stand_ins;

pub use messenger::Messenger;
pub use registry::{messengers, of_plugin, register};
pub(super) use registry::{at, find};
