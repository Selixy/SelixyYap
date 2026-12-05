use anyhow::{Result, anyhow, bail};
use keyring::Entry;

use super::Vault;

pub struct Keyring {
    service: &'static str,
}

impl Keyring {
    pub const fn new(service: &'static str) -> Self {
        Self { service }
    }

    fn entry(&self, name: &str) -> Result<Entry> {
        Entry::new(self.service, name)
            .map_err(|_| anyhow!("could not access the OS credential store"))
    }
}

impl Vault for Keyring {
    fn get(&self, name: &str) -> Result<Option<String>> {
        match self.entry(name)?.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => bail!("could not read from the OS credential store"),
        }
    }

    fn set(&self, name: &str, secret: &str) -> Result<()> {
        self.entry(name)?
            .set_password(secret)
            .map_err(|_| anyhow!("could not save in the OS credential store"))
    }

    fn delete(&self, name: &str) -> Result<()> {
        match self.entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => bail!("could not remove from the OS credential store"),
        }
    }
}
