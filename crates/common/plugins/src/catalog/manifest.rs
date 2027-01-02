use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{Messenger, Plugin};
use crate::{CONTRACT, Capability};

pub const MANIFEST_SUFFIX: &str = ".plugin.json";
const LONGEST_ID: usize = 64;

#[derive(Deserialize)]
struct Manifest {
    contract: u64,
    id: String,
    name: String,
    #[serde(default)]
    description: String,
    capabilities: Vec<Capability>,
    messenger: Option<Messenger>,
}

fn safe(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= LONGEST_ID
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

pub fn manifest_path(binary: &Path) -> Option<PathBuf> {
    let file = binary.file_name()?.to_str()?;
    let program = file
        .strip_suffix(std::env::consts::EXE_SUFFIX)
        .unwrap_or(file);
    Some(binary.with_file_name(format!("{program}{MANIFEST_SUFFIX}")))
}

pub fn manifest(file_name: &str, text: &[u8], home: &Path) -> Option<Plugin> {
    let binary = file_name.strip_suffix(MANIFEST_SUFFIX)?;
    let read: Manifest = serde_json::from_slice(text).ok()?;
    let fits = read.contract == CONTRACT
        && safe(&read.id)
        && !binary.is_empty()
        && !read.name.trim().is_empty()
        && !read.capabilities.is_empty()
        && read.capabilities.contains(&Capability::Messenger)
            == read.messenger.as_ref().is_some_and(Messenger::fits);
    fits.then(|| Plugin {
        id: read.id.into(),
        name: read.name.into(),
        description: read.description.into(),
        binary: binary.into(),
        capabilities: read.capabilities,
        messenger: read.messenger,
        home: home.to_owned(),
    })
}
