use std::path::{Path, PathBuf};

use selixyyap_instance::APP_ID;

use super::entry::{entry_enabled, write_entry};
use crate::entry::xdg_home;

pub fn enabled() -> bool {
    config().is_some_and(|config| entry_enabled(&config))
}

pub fn write(command: &[String]) -> std::io::Result<()> {
    let config = config().ok_or_else(|| std::io::Error::other("no home folder"))?;
    write_entry(&config, command)
}

pub fn remove() -> std::io::Result<()> {
    match config() {
        Some(config) => match std::fs::remove_file(entry(&config)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            result => result,
        },
        None => Ok(()),
    }
}

fn config() -> Option<PathBuf> {
    xdg_home("XDG_CONFIG_HOME", ".config")
}

pub(super) fn entry(config: &Path) -> PathBuf {
    config.join("autostart").join(format!("{}.desktop", APP_ID))
}
