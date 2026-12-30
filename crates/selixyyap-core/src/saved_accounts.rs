use selixyyap_discord::{
    accounts::{self, token_entry},
    api::Api,
    token,
};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

use crate::{
    chat::{Event, SavedAccountsCommand},
    runtime::{BackgroundRuntime, BackgroundTask},
};

pub fn start(
    runtime: &BackgroundRuntime,
    command: SavedAccountsCommand,
) -> (BackgroundTask<()>, UnboundedReceiver<Event>) {
    let (events, received) = mpsc::unbounded_channel();
    let task = runtime.spawn(async move {
        match command {
            SavedAccountsCommand::Check => {
                crate::discord_accounts::announce(&events);
                check(&events).await;
            }
            SavedAccountsCommand::Forget(id) => {
                crate::discord_accounts::forget(&id);
                crate::discord_accounts::announce(&events);
            }
        }
    });
    (task, received)
}

async fn check(events: &UnboundedSender<Event>) {
    let saved = token::with_roster(|roster, vault| {
        Ok(roster
            .accounts
            .iter()
            .map(|account| {
                let login = vault.get(&token_entry(&account.id)).ok().flatten();
                (account.id.clone(), login)
            })
            .collect::<Vec<_>>())
    });
    let saved = match saved {
        Ok(saved) => saved,
        Err(error) => return tracing::warn!(%error, "could not read the saved Discord accounts"),
    };
    for (id, login) in saved {
        let valid = match login.filter(|login| !login.is_empty()) {
            Some(login) => accepted(&id, login).await,
            None => false,
        };
        let _ = events.send(Event::DiscordAccountChecked { id, valid });
    }
}

async fn accepted(id: &str, login: String) -> bool {
    match Api::new(login) {
        Ok(api) => accounts::accepted(&api, id).await,
        Err(_) => false,
    }
}
