use std::{
    io,
    path::{Path, PathBuf},
};

use super::{
    PREVIOUS,
    apply::{apply, enabled_in},
    desktop,
};
use crate::entry::{self, xdg_home};

pub fn enabled(_: &Path) -> bool {
    list().is_some_and(|list| enabled_in(&list))
}

pub fn set(root: &Path, enabled: bool) -> io::Result<()> {
    let list = list().ok_or_else(|| io::Error::other("no home folder"))?;
    if enabled {
        entry::install();
        if !desktop_exists() {
            return Err(io::Error::other(
                "SelixyYap's desktop entry isn't installed",
            ));
        }
    }
    apply(&list, &root.join(PREVIOUS), enabled)
}

pub fn refresh(_: &Path) -> io::Result<()> {
    Ok(())
}

fn desktop_exists() -> bool {
    let mut folders = Vec::new();
    if let Some(data) = xdg_home("XDG_DATA_HOME", ".local/share") {
        folders.push(data);
    }
    let dirs = std::env::var_os("XDG_DATA_DIRS")
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    folders.extend(std::env::split_paths(&dirs).filter(|path| path.is_absolute()));
    folders
        .into_iter()
        .any(|folder| folder.join("applications").join(desktop()).exists())
}

fn list() -> Option<PathBuf> {
    xdg_home("XDG_CONFIG_HOME", ".config").map(|config| config.join("mimeapps.list"))
}
