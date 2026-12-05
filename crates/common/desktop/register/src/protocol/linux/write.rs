use std::{
    io::{self, Write},
    path::Path,
};

pub(super) fn write_list(list: &Path, text: &str) -> io::Result<()> {
    let target = match std::fs::symlink_metadata(list) {
        Ok(metadata) if metadata.file_type().is_symlink() => std::fs::canonicalize(list)?,
        _ => list.to_owned(),
    };
    let permissions = match std::fs::metadata(&target) {
        Ok(metadata) => {
            std::fs::OpenOptions::new().write(true).open(&target)?;
            metadata.permissions()
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            std::os::unix::fs::PermissionsExt::from_mode(0o644)
        }
        Err(error) => return Err(error),
    };
    let folder = target.parent().expect("the list is in a folder");
    std::fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(text.as_bytes())?;
    file.as_file().set_permissions(permissions)?;
    file.persist(&target).map(drop).map_err(|error| error.error)
}
