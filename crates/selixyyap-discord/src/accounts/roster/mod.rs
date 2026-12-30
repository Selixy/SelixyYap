use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::store::Vault;

mod change;
mod login;

pub use login::accepted;

pub(super) const INDEX: &str = "discord-accounts";
pub const MAX_ACCOUNTS: usize = 5;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    #[serde(default)]
    pub root_folder: bool,
}

impl Account {
    pub fn folder(&self, root: &Path) -> PathBuf {
        match self.root_folder {
            true => root.to_owned(),
            false => root.join("accounts").join(&self.id),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roster {
    pub active: Option<String>,
    pub accounts: Vec<Account>,
}

impl Roster {
    pub fn read(vault: &dyn Vault) -> Result<Self> {
        match vault.get(INDEX)? {
            Some(saved) => {
                serde_json::from_str(&saved).context("could not read the saved Discord accounts")
            }
            None => Ok(Self::default()),
        }
    }

    pub fn write(&self, vault: &dyn Vault) -> Result<()> {
        let saved = serde_json::to_string(self).context("could not save the Discord accounts")?;
        vault.set(INDEX, &saved)
    }
}
