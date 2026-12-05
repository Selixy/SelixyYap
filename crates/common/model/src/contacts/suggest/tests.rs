use super::{Confidence, Known, Proof, suggestions};
use crate::{
    contacts::{Account, Book},
    network::Network,
};

fn known(network: Network, id: &str, name: &str) -> Known {
    Known {
        account: Account::new(network, id),
        name: name.into(),
    }
}

fn card_with(first: &Known) -> (Book, String) {
    let mut book = Book::default();
    let card = book.create_from(first.account.clone());
    (book, card)
}

#[test]
fn the_same_name_is_probable_a_close_name_uncertain_and_another_nothing() {
    let discord = known(Network::Discord, "1", "Lorem Ipsum");
    let (book, _) = card_with(&discord);
    let people = [
        discord,
        known(Network::Messenger, "ms:a:x", " lorem  ipsum "),
        known(Network::Instagram, "ig:a:y", "Lorem Dolor"),
        known(Network::LinkedIn, "li:a:z", "Dolor"),
    ];
    let found = suggestions(&book, &people);
    let kinds: Vec<_> = found
        .iter()
        .map(|found| (found.account.id.as_str(), found.confidence, found.proofs[0]))
        .collect();
    assert_eq!(
        kinds,
        [
            ("ms:a:x", Confidence::Probable, Proof::Name),
            ("ig:a:y", Confidence::Uncertain, Proof::FirstName),
        ]
    );
}

#[test]
fn a_phone_number_is_certain_even_as_the_name_of_an_encrypted_messenger_thread() {
    let phone = known(
        Network::WhatsApp,
        "wa:acc:33678200872@s.whatsapp.net",
        "Sit",
    );
    let (book, _) = card_with(&phone);
    let people = [
        phone,
        known(Network::Messenger, "ms:a:z", "+33 6 78 20 08 72"),
        known(Network::Messenger, "ms:a:y", "06 78 20 08 72"),
        known(Network::Messenger, "ms:a:w", "+33 6 11 22 33 44"),
    ];
    let found = suggestions(&book, &people);
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|found| found.confidence == Confidence::Certain)
    );
    assert!(found.iter().all(|found| found.proofs == [Proof::Phone]));
}

#[test]
fn suggestions_come_by_confidence_and_a_refused_one_does_not_return() {
    let first = known(Network::Discord, "1", "Amet Consectetur");
    let second = known(Network::WhatsApp, "wa:a:33612345678@s.whatsapp.net", "Elit");
    let mut book = Book::default();
    let card = book.create_from(first.account.clone());
    book.create_from(second.account.clone());
    let named = known(Network::Messenger, "ms:a:x", "Amet Consectetur");
    let numbered = known(Network::Messenger, "ms:a:y", "+33612345678");
    let people = [first, second, named.clone(), numbered];
    let found = suggestions(&book, &people);
    assert_eq!(found[0].confidence, Confidence::Certain);
    assert_eq!(found[1].confidence, Confidence::Probable);
    book.ignore(named.account.clone(), &card);
    let later = suggestions(&book, &people);
    assert_eq!(later.len(), 1);
    assert_ne!(later[0].account, named.account);
    book.create_from(named.account);
    assert_eq!(suggestions(&book, &people).len(), 1);
}
