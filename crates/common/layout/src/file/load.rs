use std::path::Path;

use selixyyap_core::new_tags;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::{LAYOUT, Layout, flush, store};

impl Layout {
    pub fn read(root: &Path) -> Self {
        flush(root);
        let Ok(bytes) = std::fs::read(root.join(LAYOUT)) else {
            return Self::default();
        };
        let value = match serde_json::from_slice::<Value>(&bytes) {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(%error, "layout.json isn't JSON; starting from nothing");
                return Self::default();
            }
        };
        match Self::deserialize(&value) {
            Ok(layout) => layout,
            Err(error) => {
                tracing::warn!(%error, "layout.json has keys this window can't read");
                Self::lenient(value)
            }
        }
    }

    fn lenient(value: Value) -> Self {
        let Value::Object(keys) = value else {
            return Self::default();
        };
        let mut kept = Map::new();
        for (key, value) in keys {
            kept.insert(key.clone(), value);
            if Self::deserialize(&Value::Object(kept.clone())).is_err() {
                tracing::warn!(key, "a layout.json key this window can't read is left out");
                kept.remove(&key);
            }
        }
        Self::deserialize(&Value::Object(kept)).unwrap_or_default()
    }

    pub fn open(root: &Path, running: &str) -> Self {
        let fresh = !root.join(LAYOUT).exists();
        let mut layout = Self::read(root);
        if layout.first_version.is_none() {
            let first = new_tags::first_version(fresh, running);
            if fresh {
                store(root, "first_version", &first);
            }
            layout.first_version = Some(first);
        }
        layout
    }
}
