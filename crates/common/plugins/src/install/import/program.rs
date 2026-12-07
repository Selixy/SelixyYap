use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

use zip::ZipArchive;

use super::ImportError;
use crate::{MANIFEST_SUFFIX, Plugin, file_name, manifest};

const LARGEST_MANIFEST: u64 = 64 * 1024;

type Found = (Plugin, PathBuf);

fn described(archive: &mut ZipArchive<File>) -> Result<Option<Found>, ImportError> {
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let Some(inside) = entry.enclosed_name().map(Path::to_owned) else {
            continue;
        };
        let name = inside.file_name().and_then(|name| name.to_str());
        let Some(name) = name.filter(|name| name.ends_with(MANIFEST_SUFFIX)) else {
            continue;
        };
        let mut text = Vec::new();
        (&mut entry).take(LARGEST_MANIFEST).read_to_end(&mut text)?;
        let base = inside.parent().map(Path::to_owned).unwrap_or_default();
        if let Some(plugin) = manifest(name, &text, &base) {
            return Ok(Some((plugin, base)));
        }
    }
    Ok(None)
}

pub fn find(archive: &mut ZipArchive<File>) -> Result<Found, ImportError> {
    let (plugin, base) = described(archive)?.ok_or(ImportError::Unknown)?;
    let program = base.join(file_name(&plugin.binary));
    let held = archive.file_names().any(|name| Path::new(name) == program);
    if !held {
        return Err(ImportError::Unknown);
    }
    Ok((plugin, base))
}
