use anyhow::{Context, Result, bail};
use base64::{
    Engine,
    engine::general_purpose::{STANDARD_NO_PAD, URL_SAFE_NO_PAD},
};

use super::{
    roster::{Account, INDEX, Roster},
    store::Vault,
};

pub(super) const LEGACY: [&str; 2] = [
    "discord-token",
    "discord-probe-token",
];

pub fn token_entry(id: &str) -> String {
    format!("discord-token:{id}")
}

pub fn user_id(token: &str) -> Option<String> {
    let first = token.split('.').next()?.trim_end_matches('=');
    let decoded = STANDARD_NO_PAD
        .decode(first)
        .or_else(|_| URL_SAFE_NO_PAD.decode(first))
        .ok()?;
    let id = String::from_utf8(decoded).ok()?;
    (!id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit())).then_some(id)
}

pub fn migrate(vault: &dyn Vault) -> Result<()> {
    if vault.get(INDEX)?.is_some() {
        return Ok(());
    }
    let mut found = None;
    for name in LEGACY {
        if let Some(token) = vault.get(name)? {
            found = Some((name, token));
            break;
        }
    }
    let Some((name, token)) = found else {
        return Ok(());
    };
    let id = user_id(&token).context("the saved Discord login names no account")?;
    vault.set(&token_entry(&id), &token)?;
    if vault.get(&token_entry(&id))?.as_deref() != Some(token.as_str()) {
        bail!("the credential store didn't keep the Discord login");
    }
    let roster = Roster {
        active: Some(id.clone()),
        accounts: vec![Account {
            id,
            name: String::new(),
            avatar: None,
            root_folder: true,
        }],
    };
    roster.write(vault)?;
    for legacy in LEGACY.iter().filter(|legacy| **legacy != name) {
        vault.delete(legacy)?;
    }
    vault.delete(name)
}
