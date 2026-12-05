use selixyyap_core::{
    application::{Action, AppState, Application, Effect},
    backend::Backend,
    chat::Event,
    discord_link::Progress,
    runtime::{BackgroundRuntime, BackgroundTask},
};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::UnboundedReceiver;

mod events;
mod linking;
mod state;
pub use state::*;
mod takes;
mod visible;
