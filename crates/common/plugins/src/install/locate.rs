use std::path::{Path, PathBuf};

use crate::Plugin;

pub fn file_name(binary: &str) -> String {
    format!("{binary}{}", std::env::consts::EXE_SUFFIX)
}

pub fn plugins_folder(root: &Path) -> PathBuf {
    root.join("plugins")
}

pub fn data_folder(root: &Path, id: &str) -> PathBuf {
    let own = plugins_folder(root).join(id);
    if own.is_file() {
        return own.with_extension("data");
    }
    own
}

pub fn program_of(plugin: &Plugin) -> PathBuf {
    plugin.home.join(file_name(&plugin.binary))
}

pub fn find(plugin: &Plugin) -> Option<PathBuf> {
    Some(program_of(plugin)).filter(|path| path.is_file())
}
