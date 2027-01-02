mod capabilities;
mod kind;
mod known;
#[cfg(test)]
mod tests;

pub use capabilities::Capabilities;
pub use kind::Network;
#[cfg(any(test, feature = "stand-ins"))]
pub use known::stand_ins;
pub use known::{Messenger, messengers, of_plugin, register};

pub const LARGE_GROUP: u64 = 50;
