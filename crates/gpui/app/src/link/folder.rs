use std::path::{Path, PathBuf};

use selixyyap_instance::{Instance, Refused, Start, claim, claim_only};

const PREVIEW_FOLDER: &str = "selixyyap-gpui";

pub(super) fn preview_folder() -> std::io::Result<PathBuf> {
    let folder = std::env::temp_dir().join(PREVIEW_FOLDER);
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}

pub(super) fn hold(root: &Path, background: bool, link: Option<&str>) -> Option<Instance> {
    match claim_only(root) {
        Ok(instance) => Some(instance),
        Err(Refused::Running) => {
            hand_over(root, background, link);
            None
        }
        Err(Refused::Unknown(error)) => {
            tracing::error!(
                %error,
                folder = %root.display(),
                "could not tell whether SelixyYap already runs on this data folder; stopping"
            );
            None
        }
    }
}

fn hand_over(root: &Path, background: bool, link: Option<&str>) {
    match claim(root, true, background, link.map(str::to_owned)) {
        Start::Handed => tracing::info!(
            folder = %root.display(),
            "another SelixyYap holds this data folder; handed it this start"
        ),
        Start::Run(_) => tracing::warn!(
            folder = %root.display(),
            "another SelixyYap holds this data folder; stopping without opening anything"
        ),
    }
}
