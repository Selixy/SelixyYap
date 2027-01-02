use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use super::plugin;
use selixyyap_model::network::Network;

fn names<'a>(
    root: &'a Path,
    file: &'a str,
) -> impl Iterator<Item = (Network, std::path::PathBuf)> + 'a {
    plugin::networks().into_iter().filter_map(move |network| {
        Some((network, plugin::dir(root, network)?.join(file)))
    })
}

pub fn load(root: &Path) -> BTreeSet<String> {
    names(root, "trusted.json")
        .flat_map(|(_, path)| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            serde_json::from_str::<BTreeSet<String>>(&text).unwrap_or_default()
        })
        .collect()
}

pub fn save(root: &Path, rooms: &BTreeSet<String>) {
    for (network, path) in names(root, "trusted.json") {
        let own: BTreeSet<&String> = rooms
            .iter()
            .filter(|room| Network::of(room) == network)
            .collect();
        plugin::write_json(&path, &own, "could not remember the trusted conversations");
    }
}

pub fn load_choices(root: &Path) -> BTreeMap<String, bool> {
    names(root, "media_choices.json")
        .flat_map(|(_, path)| {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            serde_json::from_str::<BTreeMap<String, bool>>(&text).unwrap_or_default()
        })
        .collect()
}

pub fn save_choices(root: &Path, choices: &BTreeMap<String, bool>) {
    for (network, path) in names(root, "media_choices.json") {
        let own: BTreeMap<&String, &bool> = choices
            .iter()
            .filter(|(room, _)| Network::of(room) == network)
            .collect();
        plugin::write_json(&path, &own, "could not remember the conversations' file choices");
    }
}
