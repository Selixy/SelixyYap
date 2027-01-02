use std::{collections::BTreeSet, path::Path};

use super::plugin;
use selixyyap_model::network::Network;

pub fn load(root: &Path) -> BTreeSet<Network> {
    plugin::networks()
        .into_iter()
        .filter(|network| is_linked(root, *network))
        .collect()
}

pub fn is_linked(root: &Path, network: Network) -> bool {
    let Some(file) = plugin::dir(root, network).map(|dir| dir.join("linked.json")) else {
        return false;
    };
    let Ok(text) = std::fs::read_to_string(file) else {
        return false;
    };
    let names: Vec<String> = serde_json::from_str(&text).unwrap_or_default();
    names.iter().any(|name| Network::from_prefix(name) == Some(network))
}

pub fn save(root: &Path, linked: &BTreeSet<Network>) {
    for network in plugin::networks() {
        let Some(dir) = plugin::dir(root, network) else {
            continue;
        };
        let file = dir.join("linked.json");
        if linked.contains(&network) {
            let name = plugin::folder(network).unwrap_or_default();
            plugin::write_json(&file, &[name], "could not remember the linked messengers");
        } else if let Err(error) = std::fs::remove_file(&file)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(%error, "could not forget a linked messenger");
        }
    }
}
