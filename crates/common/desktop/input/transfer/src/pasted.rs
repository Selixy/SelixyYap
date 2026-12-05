use std::{path::PathBuf, sync::Mutex};

use crate::paste::{Clipboard, read};

pub type PastedFolder = Mutex<Option<tempfile::TempDir>>;

pub fn pasted_files(pasted: &PastedFolder) -> Option<Vec<PathBuf>> {
    match read() {
        Clipboard::Files(files) => Some(files),
        Clipboard::Picture(bytes, extension) => {
            let mut folder = pasted.lock().ok()?;
            if folder.is_none() {
                *folder = tempfile::Builder::new()
                    .prefix("selixyyap-pasted-")
                    .tempdir()
                    .inspect_err(
                        |error| tracing::warn!(%error, "could not make a folder for pasted pictures"),
                    )
                    .ok();
            }
            let folder = tempfile::Builder::new()
                .prefix("")
                .tempdir_in(folder.as_ref()?.path())
                .ok()?
                .keep();
            let path = folder.join(format!("image.{extension}"));
            std::fs::write(&path, bytes).ok()?;
            Some(vec![path])
        }
        Clipboard::Other => None,
    }
}
