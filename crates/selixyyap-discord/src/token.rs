use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result, bail};

use crate::accounts::{
    self, Account, Roster,
    store::{Keyring, Vault},
};

const SERVICE: &str = "dev.selixy.SelixyYap";
const LEGACY: &str = "discord-token";
const CACHE_KEY: &str = "discord-cache-key";
static VAULT: Keyring = Keyring::new(SERVICE);

fn test_link() -> &'static Mutex<Option<String>> {
    static LINK: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    LINK.get_or_init(|| {
        let unlinked = std::env::var_os("SELIXYYAP_DISCORD_TEST_UNLINKED").is_some();
        Mutex::new((!unlinked).then(|| crate::client::TEST_TOKEN.to_owned()))
    })
}

#[derive(Debug)]
pub struct NotLinked;

impl std::fmt::Display for NotLinked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("no Discord account is linked")
    }
}

impl std::error::Error for NotLinked {}

pub fn store(token: &str) -> Result<()> {
    let token = clean(token)?;
    if crate::client::test_server().is_some() {
        *test_link()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(token);
        return Ok(());
    }
    let id = accounts::user_id(&token).context("That doesn't look like a Discord token.")?;
    let mut roster = roster()?;
    let account = roster
        .accounts
        .iter()
        .find(|account| account.id == id)
        .cloned()
        .unwrap_or(Account {
            id,
            ..Account::default()
        });
    roster.add(&VAULT, &token, account)
}

pub fn roster() -> Result<Roster> {
    if let Err(error) = accounts::migrate(&VAULT) {
        tracing::warn!(%error, "could not move the Discord login to its account");
    }
    Roster::read(&VAULT)
}

pub fn load() -> Result<String> {
    if crate::client::test_server().is_some() {
        return test_link()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
            .ok_or_else(|| NotLinked.into());
    }
    let roster = roster()?;
    let token = match &roster.active {
        Some(id) => VAULT.get(&accounts::token_entry(id))?,
        None => VAULT.get(LEGACY)?,
    };
    token.ok_or_else(|| NotLinked.into())
}

pub(crate) fn cache_key() -> Result<crate::cache::Key> {
    if crate::client::test_server().is_some() {
        return Ok([7; 32]);
    }
    if let Some(key) = VAULT
        .get(CACHE_KEY)?
        .and_then(|hex| crate::cache::read_key(&hex))
    {
        return Ok(key);
    }
    let key = crate::cache::new_key();
    VAULT.set(CACHE_KEY, &crate::cache::write_key(&key))?;
    Ok(key)
}

pub fn with_roster<T>(edit: impl FnOnce(&mut Roster, &dyn Vault) -> Result<T>) -> Result<T> {
    if crate::client::test_server().is_some() {
        return edit(&mut Roster::default(), &accounts::store::Memory::default());
    }
    edit(&mut roster()?, &VAULT)
}

pub fn forget() -> Result<()> {
    crate::cache::forget();
    if crate::client::test_server().is_some() {
        *test_link()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
        return Ok(());
    }
    let mut roster = roster()?;
    if let Some(id) = roster.active.clone() {
        roster.remove(&VAULT, &id)?;
    }
    if roster.accounts.is_empty() {
        VAULT.delete(LEGACY)?;
        VAULT.delete(CACHE_KEY)?;
    }
    Ok(())
}

pub fn clean(token: &str) -> Result<String> {
    let token = token.trim().trim_matches(['"', '\'']).trim();
    if token.is_empty() || token.contains(char::is_whitespace) {
        bail!("That doesn't look like a Discord token.");
    }
    Ok(token.to_owned())
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn cleans_copied_header_values() {
        assert_eq!(clean("  \"abc.def.ghi\"\n").unwrap(), "abc.def.ghi");
        assert!(clean("   ").is_err());
        assert!(clean("Bearer abc").is_err());
    }
}
