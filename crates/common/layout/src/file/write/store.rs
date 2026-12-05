use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, OnceLock, PoisonError, mpsc},
    time::Duration,
};

use serde_json::Value;

use crate::{LAYOUT, flush_all};

pub(super) const WRITE_AFTER: Duration = Duration::from_millis(1000);

pub(super) const SET_ASIDE: &str = "layout.json.unread";

static PENDING: Mutex<BTreeMap<PathBuf, Waiting>> = Mutex::new(BTreeMap::new());

pub(super) struct Waiting {
    pub(super) layout: Value,
    pub(super) folder: bool,
}

pub(super) fn pending() -> MutexGuard<'static, BTreeMap<PathBuf, Waiting>> {
    PENDING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn store(root: &Path, key: &str, value: impl serde::Serialize) {
    let value = match serde_json::to_value(value) {
        Ok(value) => value,
        Err(error) => {
            tracing::warn!(%error, key, "could not keep the window's layout");
            return;
        }
    };
    pending()
        .entry(root.to_owned())
        .or_insert_with(|| Waiting {
            layout: on_disk(root),
            folder: root.is_dir(),
        })
        .layout[key] = value;
    writer().send(()).ok();
}

fn on_disk(root: &Path) -> Value {
    let path = root.join(LAYOUT);
    let empty = || Value::Object(Default::default());
    let Ok(bytes) = std::fs::read(&path) else {
        return empty();
    };
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(layout) if layout.is_object() => layout,
        _ => {
            tracing::warn!("layout.json isn't a layout; keeping it as {SET_ASIDE}");
            if let Err(error) = std::fs::rename(&path, root.join(SET_ASIDE)) {
                tracing::warn!(%error, "could not set layout.json aside");
            }
            empty()
        }
    }
}

fn writer() -> &'static mpsc::Sender<()> {
    static WRITER: OnceLock<mpsc::Sender<()>> = OnceLock::new();
    WRITER.get_or_init(|| {
        let (sender, changes) = mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("selixyyap-layout".into())
            .spawn(move || {
                while changes.recv().is_ok() {
                    while changes.recv_timeout(WRITE_AFTER).is_ok() {}
                    flush_all();
                }
            });
        if let Err(error) = spawned {
            tracing::warn!(%error, "no layout writer; changes are written as they're read");
        }
        sender
    })
}
