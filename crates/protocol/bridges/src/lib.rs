use selixyyap_model::bridges as model;
mod actor;
mod commands;
mod directory;
mod incoming;
mod key;
mod linked;
pub mod plugin;
mod local;
mod outgoing;
mod media;
mod members;
mod people;
mod receipts;
mod retry;
pub mod sidecar;
mod social;
mod social_replies;
mod timeline;
mod translate;
mod trust;
mod trusted;
mod view;
mod wire;
#[cfg(test)]
mod media_tests;
#[cfg(test)]
mod plugin_tests;
#[cfg(test)]
mod members_tests;
#[cfg(test)]
mod receipts_tests;
#[cfg(test)]
mod social_events_tests;
#[cfg(test)]
mod social_tests;
#[cfg(test)]
mod test_program;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod trust_tests;

pub use actor::{Bridges, Config, Wake};
pub use model::{AskKind, BridgeCommand, BridgeEvent, BridgeStatus, OWN_AUTHOR, PersonInfo};
