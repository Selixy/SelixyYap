use std::path::{Path, PathBuf};

use selixyyap_model::network::{self, Messenger, Network};
use selixyyap_plugins::{Plugin, catalogue, data_folder};

pub fn register(root: &Path) {
    let mut prefixes: Vec<String> = Vec::new();
    for plugin in catalogue(root) {
        let Some(messenger) = described(&plugin) else {
            continue;
        };
        if prefixes.contains(&messenger.prefix) {
            tracing::warn!(id = %plugin.id, "another plugin has this messenger's prefix");
            continue;
        }
        prefixes.push(messenger.prefix.clone());
        network::register(messenger);
    }
}

fn described(plugin: &Plugin) -> Option<Messenger> {
    let messenger = plugin.messenger.as_ref()?;
    Some(Messenger {
        plugin: plugin.id.to_string(),
        prefix: messenger.prefix.clone(),
        label: plugin.name.to_string(),
        logo: messenger.logo_in(&plugin.home),
        archives: messenger.archives,
        leaves_groups: messenger.leaves_groups,
    })
}

pub fn dir(root: &Path, network: Network) -> Option<PathBuf> {
    let messenger = network
        .messenger()
        .filter(|messenger| !messenger.plugin.is_empty())?;
    Some(data_folder(root, &messenger.plugin))
}

pub fn folder(network: Network) -> Option<&'static str> {
    Some(&network.messenger()?.prefix)
}
