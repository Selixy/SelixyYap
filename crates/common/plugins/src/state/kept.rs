use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct Kept {
    pub binary: Option<PathBuf>,
    pub active: bool,
}
