use std::path::Path;

use anyhow::bail;
use selixyyap_discord::{accounts::token_entry, api::Api, token};
use tokio::sync::mpsc::UnboundedSender;

use crate::chat::{Event, SavedAccount};

pub(crate) fn announce(events: &UnboundedSender<Event>) {
    let roster = match token::roster() {
        Ok(roster) => roster,
        Err(error) => return tracing::warn!(%error, "could not read the saved Discord accounts"),
    };
    let accounts = roster
        .accounts
        .into_iter()
        .map(|account| SavedAccount {
            id: account.id,
            name: account.name,
            avatar: account.avatar,
        })
        .collect();
    let _ = events.send(Event::DiscordAccounts {
        accounts,
        active: roster.active,
    });
}

pub(crate) fn switch(root: &Path, id: Option<&str>) -> anyhow::Result<()> {
    if let Some(id) = id {
        token::with_roster(|roster, vault| roster.switch(vault, id))?;
    }
    crate::keep_discord_files(root);
    Ok(())
}

pub(crate) fn forget(id: &str) {
    let removed = token::with_roster(|roster, vault| {
        if roster.active.as_deref() == Some(id) {
            bail!("the active account signs out through Unlink");
        }
        let login = vault.get(&token_entry(id))?;
        roster.remove(vault, id)?;
        Ok(login)
    });
    let login = match removed {
        Ok(login) => login,
        Err(error) => return tracing::warn!(%error, "could not forget a Discord account"),
    };
    if let Some(api) = login.and_then(|login| Api::new(login).ok()) {
        tokio::spawn(async move {
            if let Err(error) = api.logout().await {
                tracing::warn!(error = format!("{error:#}"), "could not end a Discord session");
            }
        });
    }
}

pub(crate) fn name(name: &str, avatar: Option<&str>) {
    if let Err(error) = token::with_roster(|roster, vault| roster.rename(vault, name, avatar)) {
        tracing::warn!(%error, "could not keep the Discord account's name");
    }
}
