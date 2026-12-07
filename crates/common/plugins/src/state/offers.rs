use std::{collections::BTreeMap, path::PathBuf};

use super::Kept;
use crate::{Capability, description_of};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub id: String,
    pub binary: PathBuf,
    pub capabilities: Vec<Capability>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Offers(Vec<Offer>);

impl Offers {
    pub fn read(kept: &BTreeMap<String, Kept>) -> Self {
        let offers = kept.iter().filter_map(|(id, plugin)| {
            let binary = plugin.binary.clone().filter(|_| plugin.active)?;
            let described = description_of(&binary).filter(|found| *found.id == **id)?;
            binary.is_file().then(|| Offer {
                id: id.clone(),
                binary,
                capabilities: described.capabilities,
            })
        });
        Self(offers.collect())
    }

    pub fn of(&self, capability: Capability) -> Option<&Offer> {
        self.0
            .iter()
            .find(|offer| offer.capabilities.contains(&capability))
    }

    pub fn iter(&self) -> impl Iterator<Item = &Offer> {
        self.0.iter()
    }
}
