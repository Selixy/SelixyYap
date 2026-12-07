use std::{fs, path::Path};

use super::{Plugin, manifest, manifest_path};
use crate::plugins_folder;

fn described(folder: &Path) -> impl Iterator<Item = Plugin> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|entry| {
        let name = entry.file_name();
        manifest(name.to_str()?, &fs::read(entry.path()).ok()?, folder)
    })
}

pub fn description_of(binary: &Path) -> Option<Plugin> {
    let path = manifest_path(binary)?;
    let name = path.file_name()?.to_str()?;
    manifest(name, &fs::read(&path).ok()?, path.parent()?)
}

pub fn catalogue(root: &Path) -> Vec<Plugin> {
    let top = plugins_folder(root);
    let inside = fs::read_dir(&top).into_iter().flatten().flatten();
    let mut folders: Vec<_> = inside.map(|entry| entry.path()).collect();
    folders.sort();
    folders.insert(0, top);
    let mut plugins: Vec<Plugin> = Vec::new();
    for plugin in folders.iter().flat_map(|folder| described(folder)) {
        if !plugins.iter().any(|listed| listed.id == plugin.id) {
            plugins.push(plugin);
        }
    }
    plugins.sort_by(|a, b| a.id.cmp(&b.id));
    plugins
}
