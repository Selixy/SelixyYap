use super::score::{Confidence, Proof, Traits, judge};
use crate::contacts::{Account, Book, Contact};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub account: Account,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub account: Account,
    pub contact: String,
    pub confidence: Confidence,
    pub points: u32,
    pub proofs: Vec<Proof>,
}

fn traits(known: &Known) -> Traits {
    Traits::of(&known.account.id, &known.name)
}

fn card_traits(contact: &Contact, known: &[Known]) -> Vec<Traits> {
    let own = contact.name.as_deref().map(|name| Traits::of("", name));
    let accounts = known
        .iter()
        .filter(|known| contact.accounts.contains(&known.account))
        .map(traits);
    own.into_iter().chain(accounts).collect()
}

fn best(book: &Book, known: &[Known], lone: &Known) -> Option<Suggestion> {
    let one = traits(lone);
    book.contacts
        .iter()
        .filter(|contact| {
            let refused = (lone.account.clone(), contact.id.clone());
            !book.ignored.contains(&refused)
        })
        .filter_map(|contact| {
            let score = judge(&card_traits(contact, known), &one)?;
            Some(Suggestion {
                account: lone.account.clone(),
                contact: contact.id.clone(),
                confidence: score.confidence,
                points: score.points,
                proofs: score.proofs,
            })
        })
        .max_by_key(|found| (found.confidence, found.points))
}

pub fn suggestions(book: &Book, known: &[Known]) -> Vec<Suggestion> {
    let mut found: Vec<Suggestion> = known
        .iter()
        .filter(|lone| book.holding(&lone.account).is_none())
        .filter_map(|lone| best(book, known, lone))
        .collect();
    found.sort_by_key(|found| std::cmp::Reverse((found.confidence, found.points)));
    found
}
