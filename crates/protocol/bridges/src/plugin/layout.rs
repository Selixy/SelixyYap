use std::path::{Path, PathBuf};

use serde_json::Value;

use super::ids;
use selixyyap_model::network::Network;

pub fn active(root: &Path, network: Network) -> bool {
    let Some(id) = ids::id(network) else {
        return false;
    };
    plugins(root).is_some_and(|plugins| plugins[id]["active"].as_bool() == Some(true))
}

pub fn binary(root: &Path, network: Network) -> Option<PathBuf> {
    let kept = plugins(root)
        .and_then(|plugins| {
            plugins[ids::id(network)?]["binary"]
                .as_str()
                .map(PathBuf::from)
        })
        .filter(|path| path.is_file());
    kept.or_else(|| Some(crate::sidecar::locate(ids::program(network)?)))
}

fn plugins(root: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(root.join("layout.json")).ok()?;
    let layout: Value = serde_json::from_str(&text).ok()?;
    Some(layout["plugins"].clone())
}
