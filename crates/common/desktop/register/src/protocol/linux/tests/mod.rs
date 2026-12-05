mod claims;
mod keeps;

use std::path::{Path, PathBuf};

use super::PREVIOUS;

struct Folders {
    _folder: tempfile::TempDir,
    list: PathBuf,
    previous: PathBuf,
}

fn folders() -> Folders {
    let folder = tempfile::tempdir().unwrap();
    Folders {
        list: folder.path().join("config/mimeapps.list"),
        previous: folder.path().join(PREVIOUS),
        _folder: folder,
    }
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}
