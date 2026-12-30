use anyhow::{Result, bail};

use super::{Account, MAX_ACCOUNTS, Roster};
use crate::accounts::{migrate::token_entry, store::Vault};

impl Roster {
    pub fn add(&mut self, vault: &dyn Vault, token: &str, account: Account) -> Result<()> {
        let known = self.accounts.iter().position(|kept| kept.id == account.id);
        if known.is_none() && self.accounts.len() >= MAX_ACCOUNTS {
            bail!("You can add up to {MAX_ACCOUNTS} accounts.");
        }
        vault.set(&token_entry(&account.id), token)?;
        self.active = Some(account.id.clone());
        match known {
            Some(index) => {
                let kept = &mut self.accounts[index];
                kept.name = account.name;
                kept.avatar = account.avatar;
            }
            None => self.accounts.push(account),
        }
        self.write(vault)
    }

    pub fn remove(&mut self, vault: &dyn Vault, id: &str) -> Result<()> {
        self.accounts.retain(|account| account.id != id);
        if self.active.as_deref() == Some(id) {
            self.active = self.accounts.first().map(|account| account.id.clone());
        }
        self.write(vault)?;
        vault.delete(&token_entry(id))
    }

    pub fn switch(&mut self, vault: &dyn Vault, id: &str) -> Result<()> {
        if !self.accounts.iter().any(|account| account.id == id) {
            bail!("That account isn't saved on this device.");
        }
        self.active = Some(id.to_owned());
        self.write(vault)
    }

    pub fn sign_out(&mut self, vault: &dyn Vault) -> Result<()> {
        self.active = None;
        self.write(vault)
    }

    pub fn rename(&mut self, vault: &dyn Vault, name: &str, avatar: Option<&str>) -> Result<()> {
        let active = self.active.clone();
        let Some(account) = self
            .accounts
            .iter_mut()
            .find(|account| Some(&account.id) == active.as_ref())
        else {
            return Ok(());
        };
        if account.name == name && account.avatar.as_deref() == avatar {
            return Ok(());
        }
        account.name = name.to_owned();
        account.avatar = avatar.map(str::to_owned);
        self.write(vault)
    }
}
