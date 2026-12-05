use super::{ID, TOKEN, flaky::Flaky};
use crate::accounts::{Roster, migrate, store::Vault, token_entry};

fn holding(token: &str) -> Flaky {
    let vault = Flaky::default();
    vault.kept.set("discord-token", token).unwrap();
    vault
}

fn still_there(vault: &Flaky) {
    assert_eq!(vault.get("discord-token").unwrap().as_deref(), Some(TOKEN));
    assert_eq!(Roster::read(vault).unwrap(), Roster::default());
}

#[test]
fn keeps_the_login_when_the_store_refuses_or_loses_it() {
    let mut refused = holding(TOKEN);
    refused.refuses = Some("discord-token:");
    assert!(migrate(&refused).is_err());
    still_there(&refused);
    let mut lost = holding(TOKEN);
    lost.loses = Some("discord-token:");
    assert!(migrate(&lost).is_err());
    still_there(&lost);
    let mut unlisted = holding(TOKEN);
    unlisted.refuses = Some("discord-accounts");
    assert!(migrate(&unlisted).is_err());
    still_there(&unlisted);
    unlisted.refuses = None;
    migrate(&unlisted).unwrap();
    assert_eq!(unlisted.get(&token_entry(ID)).unwrap().as_deref(), Some(TOKEN));
}

#[test]
fn keeps_the_login_when_the_old_entry_stays() {
    let mut vault = holding(TOKEN);
    vault.keeps_old = true;
    assert!(migrate(&vault).is_err());
    assert_eq!(vault.get(&token_entry(ID)).unwrap().as_deref(), Some(TOKEN));
    vault.keeps_old = false;
    migrate(&vault).unwrap();
    let roster = Roster::read(&vault).unwrap();
    assert_eq!(roster.active.as_deref(), Some(ID));
    assert_eq!(vault.get(&token_entry(ID)).unwrap().as_deref(), Some(TOKEN));
}

#[test]
fn keeps_a_login_naming_no_account_through_relaunches() {
    let vault = holding("unreadable");
    for _ in 0..3 {
        assert!(migrate(&vault).is_err());
        assert_eq!(vault.get("discord-token").unwrap().as_deref(), Some("unreadable"));
    }
}

#[test]
fn moves_the_probe_login_once_across_relaunches() {
    let vault = Flaky::default();
    vault.kept.set("discord-probe-token", TOKEN).unwrap();
    for _ in 0..3 {
        migrate(&vault).unwrap();
        assert_eq!(vault.get(&token_entry(ID)).unwrap().as_deref(), Some(TOKEN));
    }
    assert_eq!(vault.get("discord-probe-token").unwrap(), None);
}
