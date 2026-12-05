use std::path::Path;

use super::platform;

pub const SUPPORTED: bool = cfg!(any(windows, target_os = "linux"));

pub fn discord_enabled(root: &Path) -> bool {
    platform::enabled(root)
}

pub fn set_discord_enabled(root: &Path, enabled: bool) -> std::io::Result<()> {
    platform::set(root, enabled)
}

pub fn refresh(root: &Path) {
    if let Err(error) = platform::refresh(root) {
        tracing::warn!(%error, "could not update Discord link handling");
    }
}

#[cfg(windows)]
pub(super) fn command(root: &Path) -> std::io::Result<Vec<String>> {
    use crate::quote::path_text;
    let mut command = vec![path_text(std::env::current_exe()?)?];
    let usual = selixyyap_core::default_directory().ok();
    if usual.as_deref() != Some(root) {
        command.extend([
            "--data-dir".to_owned(),
            path_text(std::path::absolute(root)?)?,
        ]);
    }
    Ok(command)
}
