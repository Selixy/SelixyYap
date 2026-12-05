use std::path::Path;

pub fn enabled(_: &Path) -> bool {
    false
}

pub fn set(_: &Path, _: bool) -> std::io::Result<()> {
    Err(std::io::Error::other(
        "opening Discord links here isn't supported on this platform",
    ))
}

pub fn refresh(_: &Path) -> std::io::Result<()> {
    Ok(())
}
