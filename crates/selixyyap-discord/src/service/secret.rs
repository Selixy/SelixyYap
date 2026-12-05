// A private account value held in memory only: never serialised, never printed.
use std::sync::Arc;

use serde_json::Value;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret(Arc<str>);

impl Secret {
    pub fn from_field(user: &Value, key: &str) -> Option<Self> {
        user[key]
            .as_str()
            .filter(|text| !text.is_empty())
            .map(|text| Self(text.into()))
    }

    pub fn reveal(&self) -> Arc<str> {
        self.0.clone()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Secret")
    }
}
