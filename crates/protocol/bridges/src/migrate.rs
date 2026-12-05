use std::path::Path;

use super::{linked, plugin, trusted};
use selixyyap_model::network::{BRIDGED, Network};

pub fn run(root: &Path) {
    let old = root.join("bridges");
    if !old.is_dir() {
        return;
    }
    let linked_before = old.join("linked.json");
    if let Ok(text) = std::fs::read_to_string(&linked_before) {
        let names: Vec<String> = serde_json::from_str(&text).unwrap_or_default();
        let set: std::collections::BTreeSet<Network> = names
            .iter()
            .filter_map(|name| Network::from_sidecar(name))
            .collect();
        linked::save(root, &set);
        remove(&linked_before);
    }
    let trusted_before = old.join("trusted.json");
    if let Ok(text) = std::fs::read_to_string(&trusted_before) {
        let rooms: std::collections::BTreeSet<String> =
            serde_json::from_str(&text).unwrap_or_default();
        trusted::save(root, &rooms);
        remove(&trusted_before);
    }
    for network in BRIDGED {
        let (Some(dir), Some(folder)) = (plugin::dir(root, network), plugin::folder(network))
        else {
            continue;
        };
        let from = old.join(folder);
        if !from.is_dir() {
            continue;
        }
        let moved = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::rename(&from, dir.join(folder)));
        if let Err(error) = moved {
            tracing::warn!(%error, "could not move a messenger's data into its plugin");
        }
    }
}

fn remove(path: &Path) {
    if let Err(error) = std::fs::remove_file(path) {
        tracing::warn!(%error, "could not remove a messenger's old list");
    }
}
