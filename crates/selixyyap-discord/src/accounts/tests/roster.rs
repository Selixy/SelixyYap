use std::path::Path;

use super::{ID, TOKEN};
use crate::accounts::{
    Account, MAX_ACCOUNTS, Roster, migrate,
    store::{Memory, Vault},
    token_entry, user_id,
};

fn account(id: &str) -> Account {
    Account {
        id: id.to_owned(),
        name: format!("name-{id}"),
        avatar: None,
        root_folder: false,
    }
}

#[test]
fn reads_the_account_a_token_belongs_to() {
    assert_eq!(user_id(TOKEN).as_deref(), Some(ID));
    assert_eq!(user_id("MTQwMDAwMDAwMDAwMDAwMDAwMQ==.x.y").as_deref(), Some(ID));
    assert_eq!(user_id("not a token"), None);
}

#[test]
fn moves_the_single_login_to_its_account_without_losing_it() {
    let vault = Memory::default();
    vault.set("discord-token", TOKEN).unwrap();
    migrate(&vault).unwrap();
    assert_eq!(vault.get(&token_entry(ID)).unwrap().as_deref(), Some(TOKEN));
    assert_eq!(vault.get("discord-token").unwrap(), None);
    let roster = Roster::read(&vault).unwrap();
    assert_eq!(roster.active.as_deref(), Some(ID));
    assert!(roster.accounts[0].root_folder);
    assert_eq!(roster.accounts[0].folder(Path::new("/d")), Path::new("/d"));
    migrate(&vault).unwrap();
    assert_eq!(Roster::read(&vault).unwrap(), roster);
}

#[test]
fn keeps_a_login_it_cannot_place() {
    let vault = Memory::default();
    vault.set("discord-token", "unreadable").unwrap();
    assert!(migrate(&vault).is_err());
    assert_eq!(vault.get("discord-token").unwrap().as_deref(), Some("unreadable"));
    let empty = Memory::default();
    migrate(&empty).unwrap();
    assert_eq!(Roster::read(&empty).unwrap(), Roster::default());
}

#[test]
fn adds_switches_and_removes_up_to_discords_limit() {
    let vault = Memory::default();
    let mut roster = Roster::default();
    for id in 1..=MAX_ACCOUNTS {
        roster.add(&vault, &format!("t{id}"), account(&id.to_string())).unwrap();
    }
    assert_eq!(roster.active.as_deref(), Some("5"));
    assert!(roster.add(&vault, "t6", account("6")).is_err());
    roster.add(&vault, "t2b", account("2")).unwrap();
    assert_eq!(roster.accounts.len(), MAX_ACCOUNTS);
    assert_eq!(vault.get(&token_entry("2")).unwrap().as_deref(), Some("t2b"));
    roster.remove(&vault, "2").unwrap();
    assert_eq!(roster.active.as_deref(), Some("1"));
    assert_eq!(vault.get(&token_entry("2")).unwrap(), None);
    assert_eq!(Roster::read(&vault).unwrap(), roster);
    assert_eq!(roster.accounts[0].folder(Path::new("/d")), Path::new("/d/accounts/1"));
}

#[test]
fn switches_to_a_saved_account_and_names_the_active_one() {
    let vault = Memory::default();
    let mut roster = Roster::default();
    roster.add(&vault, "t1", account("1")).unwrap();
    roster.add(&vault, "t2", account("2")).unwrap();
    assert!(roster.switch(&vault, "9").is_err());
    roster.switch(&vault, "1").unwrap();
    roster.rename(&vault, "first", Some("hash")).unwrap();
    let kept = Roster::read(&vault).unwrap();
    assert_eq!(kept.active.as_deref(), Some("1"));
    assert_eq!(kept.accounts[0].name, "first");
    assert_eq!(kept.accounts[0].avatar.as_deref(), Some("hash"));
    assert_eq!(kept.accounts[1].name, "name-2");
}
