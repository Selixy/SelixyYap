use std::path::{Path, PathBuf};

use selixyyap_core::{i18n, i18n_plugins};

use crate::Prefs;

impl Prefs {
    pub fn active_plugins(&self) -> impl Iterator<Item = &str> {
        self.plugins
            .iter()
            .filter(|(_, plugin)| plugin.active)
            .map(|(id, _)| id.as_str())
    }
}

pub fn load_translations<'a>(root: &Path, plugins: impl IntoIterator<Item = &'a str>) {
    if let Some(folder) = lang_folder() {
        i18n::set_lang_dir(folder);
    }
    i18n::load_current();
    i18n_plugins::load(root, plugins);
}

fn lang_folder() -> Option<PathBuf> {
    std::env::var_os("SELIXYYAP_LANG")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::current_exe()
                .ok()?
                .parent()
                .map(|dir| dir.join("lang"))
        })
        .filter(|folder| folder.is_dir())
}
