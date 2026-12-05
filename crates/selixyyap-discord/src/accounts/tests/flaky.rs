use anyhow::{Result, bail};

use crate::accounts::store::{Memory, Vault};

#[derive(Default)]
pub(super) struct Flaky {
    pub(super) kept: Memory,
    pub(super) refuses: Option<&'static str>,
    pub(super) loses: Option<&'static str>,
    pub(super) keeps_old: bool,
}

impl Vault for Flaky {
    fn get(&self, name: &str) -> Result<Option<String>> {
        self.kept.get(name)
    }

    fn set(&self, name: &str, secret: &str) -> Result<()> {
        if self.refuses.is_some_and(|refused| name.starts_with(refused)) {
            bail!("the credential store is locked");
        }
        if self.loses.is_some_and(|lost| name.starts_with(lost)) {
            return Ok(());
        }
        self.kept.set(name, secret)
    }

    fn delete(&self, name: &str) -> Result<()> {
        if self.keeps_old {
            bail!("the credential store is locked");
        }
        self.kept.delete(name)
    }
}
