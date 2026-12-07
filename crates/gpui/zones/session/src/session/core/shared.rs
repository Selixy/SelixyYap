use std::{
    path::Path,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use selixyyap_plugins::Offers;
use selixyyap_words::Plugins;

#[derive(Clone)]
pub struct SharedWords(Arc<Mutex<Plugins>>);

impl SharedWords {
    pub(super) fn new(root: &Path, offers: Offers) -> Self {
        let mut plugins = Plugins::new(root);
        plugins.offer(offers);
        Self(Arc::new(Mutex::new(plugins)))
    }

    pub fn lock(&self) -> MutexGuard<'_, Plugins> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
