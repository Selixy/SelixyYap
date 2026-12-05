use super::Book;
use crate::{contacts::Account, network::Network};

fn account(network: Network, id: &str) -> Account {
    Account::new(network, id)
}

#[test]
fn a_new_card_has_its_account_as_the_main_one_and_cards_get_distinct_ids() {
    let mut book = Book::default();
    let alice = account(Network::WhatsApp, "wa:a:alice");
    let (first, second) = (
        book.create_from(alice.clone()),
        book.create_from(account(Network::Discord, "2")),
    );
    assert_ne!(first, second);
    let card = book.get(&first).unwrap();
    assert_eq!(card.accounts, [alice.clone()]);
    assert_eq!(card.main, Some(alice));
    assert!(card.name.is_none());
}

#[test]
fn an_account_is_on_one_card_only_and_making_a_card_from_it_takes_it_from_the_other() {
    let mut book = Book::default();
    let alice = account(Network::WhatsApp, "wa:a:alice");
    let first = book.create_from(account(Network::Discord, "1"));
    book.link(&first, alice.clone());
    let second = book.create_from(alice.clone());
    assert_eq!(book.get(&first).unwrap().accounts.len(), 1);
    assert_eq!(
        book.holding(&alice).map(|card| card.id.clone()),
        Some(second)
    );
}

#[test]
fn adding_an_account_to_a_card_keeps_the_main_one_and_unlinking_clears_it() {
    let mut book = Book::default();
    let (discord, other) = (
        account(Network::Discord, "1"),
        account(Network::Messenger, "ms:a:b"),
    );
    let card = book.create_from(discord.clone());
    book.link(&card, other.clone());
    assert_eq!(book.get(&card).unwrap().main, Some(discord.clone()));
    book.set_main(&card, Some(other.clone()));
    assert_eq!(book.get(&card).unwrap().main, Some(other));
    book.set_main(&card, Some(account(Network::Instagram, "ig:a:c")));
    assert_eq!(
        book.get(&card).unwrap().main,
        Some(account(Network::Messenger, "ms:a:b")),
        "not linked, not chosen"
    );
    book.unlink(&card, &account(Network::Messenger, "ms:a:b"));
    assert_eq!(book.get(&card).unwrap().main, None);
    assert_eq!(book.get(&card).unwrap().accounts, [discord]);
}

#[test]
fn a_name_is_the_persons_own_and_empty_takes_it_back() {
    let mut book = Book::default();
    let card = book.create_from(account(Network::Discord, "1"));
    book.rename(&card, "  Ipsum ");
    assert_eq!(book.get(&card).unwrap().name.as_deref(), Some("Ipsum"));
    book.rename(&card, " ");
    let card = book.get(&card).unwrap();
    assert!(card.name.is_none());
}

#[test]
fn deleting_a_card_forgets_its_refused_merges() {
    let mut book = Book::default();
    let card = book.create_from(account(Network::Discord, "1"));
    book.ignore(account(Network::Messenger, "ms:a:b"), &card);
    book.ignore(account(Network::Messenger, "ms:a:b"), &card);
    assert_eq!(book.ignored.len(), 1);
    book.delete(&card);
    assert!(book.ignored.is_empty() && book.contacts.is_empty());
}
