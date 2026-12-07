use std::{
    path::Path,
    time::{Duration, Instant},
};

use selixyyap_plugins::{Offer, data_folder};

use super::{Process, Words};

const RETRY: Duration = Duration::from_secs(10);

#[derive(Default)]
pub(super) enum Running {
    #[default]
    Off,
    Failed(Instant),
    On(Box<dyn Words>),
}

impl Running {
    pub(super) fn started(&mut self, root: &Path, offer: &Offer) -> Option<&mut dyn Words> {
        let waiting = matches!(self, Self::Failed(at) if at.elapsed() < RETRY);
        if !waiting && !matches!(self, Self::On(_)) {
            let data = data_folder(root, &offer.id);
            *self = match Process::start(&offer.binary, &data, &offer.capabilities) {
                Ok(process) => Self::On(Box::new(process)),
                Err(error) => {
                    tracing::warn!(%error, id = offer.id, "could not start a plugin");
                    Self::Failed(Instant::now())
                }
            };
        }
        match self {
            Self::On(words) => Some(words.as_mut()),
            _ => None,
        }
    }
}
