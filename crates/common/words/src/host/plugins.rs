use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use selixyyap_plugins::{Capability, Offers};

use super::{Running, Words};

#[derive(Default)]
pub struct Plugins {
    root: PathBuf,
    offers: Offers,
    running: BTreeMap<String, Running>,
}

impl Plugins {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            ..Self::default()
        }
    }

    pub fn offer(&mut self, offers: Offers) {
        self.running
            .retain(|id, _| offers.iter().any(|offer| offer.id == *id));
        self.offers = offers;
    }

    pub fn answering(&mut self, capability: Capability) -> Option<&mut dyn Words> {
        let offer = self.offers.of(capability)?;
        let running = self.running.entry(offer.id.clone()).or_default();
        running.started(&self.root, offer)
    }

    pub fn install(&mut self, id: &str, words: Box<dyn Words>) {
        self.running.insert(id.to_owned(), Running::On(words));
    }

    pub fn running(&self) -> bool {
        self.running
            .values()
            .any(|running| matches!(running, Running::On(_)))
    }
}
