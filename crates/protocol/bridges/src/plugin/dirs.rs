use std::path::{Path, PathBuf};

use super::ids;
use selixyyap_model::network::Network;

pub fn dir(root: &Path, network: Network) -> Option<PathBuf> {
    Some(root.join("plugins").join(ids::id(network)?))
}
