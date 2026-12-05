use std::path::Path;

use selixyyap_core::layout_file;

use super::store::{Waiting, pending};

pub fn flush(root: &Path) {
    let mut pending = pending();
    if let Some(waiting) = pending.remove(root) {
        write(root, &waiting);
    }
}

pub fn flush_all() {
    let mut pending = pending();
    for (root, waiting) in std::mem::take(&mut *pending) {
        write(&root, &waiting);
    }
}

fn write(root: &Path, waiting: &Waiting) {
    if waiting.folder && !root.is_dir() {
        return;
    }
    let written = serde_json::to_vec(&waiting.layout)
        .map_err(std::io::Error::from)
        .and_then(|bytes| layout_file::write(root, &bytes));
    if let Err(error) = written {
        tracing::warn!(%error, "could not keep the window's layout");
    }
}
