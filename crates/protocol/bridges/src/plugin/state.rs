use std::{collections::BTreeMap, path::Path};

use selixyyap_model::bridges::Programs;
use selixyyap_plugins::{Capability, Kept, Offers};
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default)]
struct Layout {
    plugins: BTreeMap<String, Kept>,
}

pub fn programs(root: &Path) -> Programs {
    let text = std::fs::read(root.join("layout.json")).unwrap_or_default();
    let layout: Layout = serde_json::from_slice(&text).unwrap_or_default();
    offered(&Offers::read(&layout.plugins))
}

pub fn offered(offers: &Offers) -> Programs {
    offers
        .iter()
        .filter(|offer| offer.capabilities.contains(&Capability::Messenger))
        .map(|offer| (offer.id.clone(), offer.binary.clone()))
        .collect()
}
