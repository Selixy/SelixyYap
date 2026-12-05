use std::{
    path::Path,
    time::{Duration, Instant},
};

use super::Launch;
use crate::listen::ask;

const PATIENCE: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_millis(100);

pub(crate) fn activation_token() -> Option<String> {
    #[cfg(target_os = "linux")]
    for name in ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"] {
        if let Ok(token) = std::env::var(name)
            && !token.is_empty()
            && !token.contains(char::is_whitespace)
        {
            return Some(token);
        }
    }
    None
}

pub(crate) fn hand(root: &Path, launch: &Launch) -> bool {
    let started = Instant::now();
    loop {
        match ask(root, launch) {
            Ok(()) => return true,
            Err(error) if started.elapsed() >= PATIENCE => {
                tracing::warn!(%error, "could not reach the running SelixyYap");
                return false;
            }
            Err(_) => std::thread::sleep(RETRY),
        }
    }
}
