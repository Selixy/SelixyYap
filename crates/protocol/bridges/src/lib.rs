use selixyyap_model::bridges as model;
#[cfg(feature = "bridges")]
mod actor;
#[cfg(feature = "bridges")]
mod commands;
#[cfg(feature = "bridges")]
mod directory;
#[cfg(feature = "bridges")]
mod incoming;
#[cfg(feature = "bridges")]
mod key;
#[cfg(feature = "bridges")]
mod linked;
#[cfg(feature = "bridges")]
mod migrate;
#[cfg(feature = "bridges")]
pub mod plugin;
#[cfg(feature = "bridges")]
mod local;
#[cfg(feature = "bridges")]
mod outgoing;
#[cfg(feature = "bridges")]
mod media;
#[cfg(feature = "bridges")]
mod members;
#[cfg(feature = "bridges")]
mod people;
#[cfg(feature = "bridges")]
mod receipts;
#[cfg(feature = "bridges")]
mod retry;
#[cfg(feature = "bridges")]
pub mod sidecar;
#[cfg(feature = "bridges")]
mod social;
#[cfg(feature = "bridges")]
mod social_replies;
#[cfg(feature = "bridges")]
mod timeline;
#[cfg(feature = "bridges")]
mod translate;
#[cfg(feature = "bridges")]
mod trust;
#[cfg(feature = "bridges")]
mod trusted;
#[cfg(feature = "bridges")]
mod view;
#[cfg(feature = "bridges")]
mod wire;
#[cfg(all(test, feature = "bridges"))]
mod media_tests;
#[cfg(all(test, feature = "bridges"))]
mod plugin_tests;
#[cfg(all(test, feature = "bridges"))]
mod members_tests;
#[cfg(all(test, feature = "bridges"))]
mod receipts_tests;
#[cfg(all(test, feature = "bridges"))]
mod social_events_tests;
#[cfg(all(test, feature = "bridges"))]
mod social_tests;
#[cfg(all(test, feature = "bridges"))]
mod tests;
#[cfg(all(test, feature = "bridges"))]
mod trust_tests;

#[cfg(feature = "bridges")]
pub use actor::{Bridges, Config, Wake};
pub use model::{AVAILABLE, AskKind, BridgeCommand, BridgeEvent, BridgeStatus, OWN_AUTHOR, PersonInfo};
