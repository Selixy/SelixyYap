use std::{io::Read, os::unix::net::UnixListener, path::Path, time::Duration};

use selixyyap_core::private::only_mine;

use super::line::{SOCKET, launch_from_line};
use crate::claim::Launch;

pub(crate) struct Listener(Option<UnixListener>);

impl Listener {
    pub(crate) fn bind(root: &Path) -> Option<Self> {
        let path = root.join(SOCKET);
        let _ = std::fs::remove_file(&path);
        let bound = UnixListener::bind(&path)
            .and_then(|listener| only_mine(&path, 0o600).map(|()| listener));
        match bound {
            Ok(listener) => Some(Self(Some(listener))),
            Err(error) => {
                tracing::warn!(%error, "starting SelixyYap again can't show this window");
                None
            }
        }
    }

    pub(crate) fn listen(&mut self, opened: impl Fn(Launch) + Send + 'static) {
        let Some(listener) = self.0.take() else {
            return;
        };
        let thread = std::thread::Builder::new()
            .name("selixyyap-instance".into())
            .stack_size(64 * 1024)
            .spawn(move || {
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { continue };
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                    let mut request = String::new();
                    if stream.take(4096).read_to_string(&mut request).is_err() {
                        continue;
                    }
                    if let Some(launch) = launch_from_line(&request) {
                        opened(launch);
                    }
                }
            });
        if let Err(error) = thread {
            tracing::warn!(%error, "starting SelixyYap again can't show this window");
        }
    }
}
