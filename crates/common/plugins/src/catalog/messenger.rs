use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

const LONGEST_PREFIX: usize = 16;
const TAKEN: [&str; 6] = ["d", "discord", "file", "data", "http", "https"];

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Messenger {
    pub prefix: String,
    #[serde(default)]
    pub logo: Option<String>,
    #[serde(default)]
    pub archives: bool,
    #[serde(default)]
    pub leaves_groups: bool,
}

impl Messenger {
    pub fn fits(&self) -> bool {
        (1..=LONGEST_PREFIX).contains(&self.prefix.len())
            && self.prefix.bytes().all(|byte| byte.is_ascii_lowercase())
            && !TAKEN.contains(&self.prefix.as_str())
            && self.logo.as_deref().is_none_or(inside)
    }

    pub fn logo_in(&self, home: &Path) -> Option<PathBuf> {
        Some(home.join(self.logo.as_deref()?)).filter(|path| path.is_file())
    }
}

fn inside(path: &str) -> bool {
    Path::new(path)
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
}
