use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

use zip::ZipArchive;

use super::ImportError;

const LARGEST: u64 = 512 * 1024 * 1024;
const LARGEST_TOTAL: u64 = 2 * 1024 * 1024 * 1024;

pub fn all(archive: &mut ZipArchive<File>, base: &Path, folder: &Path) -> Result<(), ImportError> {
    let mut total = 0_u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let Some(name) = entry.enclosed_name().map(Path::to_owned) else {
            continue;
        };
        let Ok(relative) = name.strip_prefix(base) else {
            continue;
        };
        if entry.is_file() {
            total += copy(&mut entry, &folder.join(relative), total)?;
        }
    }
    Ok(())
}

fn copy(entry: &mut impl Read, target: &Path, total: u64) -> Result<u64, ImportError> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if target.exists() {
        std::fs::remove_file(target)?;
    }
    let mut out = File::create(target)?;
    let copied = io::copy(&mut entry.take(LARGEST + 1), &mut out)?;
    if copied > LARGEST || total + copied > LARGEST_TOTAL {
        drop(out);
        std::fs::remove_file(target)?;
        return Err(ImportError::TooLarge);
    }
    Ok(copied)
}

#[cfg(unix)]
pub fn set_executable(target: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(target, std::fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
pub fn set_executable(_: &Path) -> io::Result<()> {
    Ok(())
}
