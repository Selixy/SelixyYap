use std::{
    path::Path,
    time::{Duration, SystemTime},
};

use super::{Prepared, Progress, Target, WORKSPACE, relaunch::relaunch, run_installer};
use crate::Release;

const ABANDONED_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

impl Prepared {
    pub fn finish(&self, arguments: &[String]) -> Result<(), String> {
        self.put_in_place()?;
        match self {
            Prepared::AppImage { current, .. } => relaunch(current, arguments),
            Prepared::Installer { installer, program } => {
                run_installer(installer, program, arguments)
            }
        }
    }

    pub(super) fn put_in_place(&self) -> Result<(), String> {
        if let Prepared::AppImage { new, current } = self {
            std::fs::rename(new, current).map_err(|error| error.to_string())?;
            self.discard();
        }
        Ok(())
    }

    pub fn discard(&self) {
        let file = match self {
            Prepared::AppImage { new, .. } => new,
            Prepared::Installer { installer, .. } => installer,
        };
        if let Some(workspace) = file.parent() {
            let _ = std::fs::remove_dir_all(workspace);
        }
    }
}

pub async fn fetch(release: Release, target: Target) -> Result<Prepared, String> {
    sweep(&target.folder(), ABANDONED_AFTER);
    super::prepare(
        &crate::client()?,
        &release,
        &target,
        std::sync::Arc::new(Progress::default()),
    )
    .await
}

fn sweep(folder: &Path, age: Duration) {
    let now = SystemTime::now();
    let old = |entry: &std::fs::DirEntry| {
        entry
            .metadata()
            .and_then(|kept| kept.modified())
            .is_ok_and(|at| now.duration_since(at).is_ok_and(|since| since >= age))
    };
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(WORKSPACE) && old(&entry) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_abandoned_downloads_are_swept() {
        let folder = tempfile::tempdir().unwrap();
        let abandoned = folder.path().join(format!("{WORKSPACE}1-1"));
        let other = folder.path().join("SelixyYap.AppImage");
        std::fs::create_dir(&abandoned).unwrap();
        std::fs::write(&other, b"kept").unwrap();
        sweep(folder.path(), ABANDONED_AFTER);
        assert!(abandoned.exists());
        sweep(folder.path(), Duration::ZERO);
        assert!(!abandoned.exists());
        assert!(other.exists());
    }
}
