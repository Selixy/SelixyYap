mod error;
mod program;
mod unpack;

use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::Arc,
};

pub use error::ImportError;

use crate::plugins_folder;

pub fn import(zip: &Path, root: &Path) -> Result<(Arc<str>, PathBuf), ImportError> {
    let mut archive = zip::ZipArchive::new(File::open(zip)?).map_err(|_| ImportError::NotZip)?;
    let (plugin, base) = program::find(&mut archive)?;
    let folder = plugins_folder(root).join(&*plugin.id);
    unpack::all(&mut archive, &base, &folder)?;
    let binary = folder.join(crate::file_name(&plugin.binary));
    unpack::set_executable(&binary)?;
    Ok((plugin.id, binary))
}
