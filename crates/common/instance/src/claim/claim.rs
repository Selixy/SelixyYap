use std::{
    fs::{File, TryLockError},
    io,
    path::Path,
};

use super::{Instance, Launch, Refused, Start, activation_token, hand};
use crate::listen::Listener;

const LOCK: &str = "instance.lock";

pub fn claim(root: &Path, alone: bool, background: bool, link: Option<String>) -> Start {
    claim_with(
        root,
        alone,
        background,
        Launch {
            token: activation_token(),
            link,
        },
    )
}

pub(super) fn claim_with(root: &Path, alone: bool, background: bool, launch: Launch) -> Start {
    match claim_only(root) {
        Ok(instance) => Start::Run(instance),
        Err(Refused::Running) if !alone => {
            tracing::info!("another SelixyYap runs on this folder; starting one more");
            Start::Run(Instance::default())
        }
        Err(Refused::Running) if background && launch.link.is_none() => {
            tracing::info!("SelixyYap already runs; nothing to start in the tray");
            Start::Handed
        }
        Err(Refused::Running) => {
            if hand(root, &launch) {
                tracing::info!("SelixyYap already runs; showed its window");
                Start::Handed
            } else {
                tracing::warn!("SelixyYap already runs but didn't answer; starting another");
                Start::Run(Instance::default())
            }
        }
        Err(Refused::Unknown(error)) => {
            tracing::warn!(%error, "could not tell whether SelixyYap already runs");
            Start::Run(Instance::default())
        }
    }
}

pub fn claim_only(root: &Path) -> Result<Instance, Refused> {
    let lock = lock_file(root).map_err(Refused::Unknown)?;
    match lock.try_lock() {
        Ok(()) => Ok(Instance {
            _lock: Some(lock),
            listener: Listener::bind(root),
        }),
        Err(TryLockError::WouldBlock) => Err(Refused::Running),
        Err(TryLockError::Error(error)) => Err(Refused::Unknown(error)),
    }
}

fn lock_file(root: &Path) -> io::Result<File> {
    std::fs::create_dir_all(root)?;
    File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(root.join(LOCK))
}
