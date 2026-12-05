use serde::{Deserialize, Serialize};

use crate::contacts::{Account, Contact};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Book {
    pub contacts: Vec<Contact>,
    pub ignored: Vec<(Account, String)>,
}

impl Book {
    pub fn create_from(&mut self, account: Account) -> String {
        let next = self
            .contacts
            .iter()
            .filter_map(|contact| contact.id.strip_prefix('c')?.parse::<u64>().ok())
            .max()
            .map_or(1, |last| last + 1);
        let id = format!("c{next}");
        self.contacts.push(Contact {
            id: id.clone(),
            ..Contact::default()
        });
        self.link(&id, account.clone());
        self.set_main(&id, Some(account));
        id
    }

    pub fn delete(&mut self, id: &str) {
        self.contacts.retain(|contact| contact.id != id);
        self.ignored.retain(|(_, card)| card != id);
    }

    pub fn link(&mut self, id: &str, account: Account) {
        if !self.contacts.iter().any(|contact| contact.id == id) {
            return;
        }
        for contact in &mut self.contacts {
            contact.accounts.retain(|linked| *linked != account);
            if contact.main.as_ref() == Some(&account) {
                contact.main = None;
            }
        }
        if let Some(contact) = self.contacts.iter_mut().find(|contact| contact.id == id) {
            contact.accounts.push(account);
        }
    }

    pub fn unlink(&mut self, id: &str, account: &Account) {
        if let Some(contact) = self.contacts.iter_mut().find(|contact| contact.id == id) {
            contact.accounts.retain(|linked| linked != account);
            if contact.main.as_ref() == Some(account) {
                contact.main = None;
            }
        }
    }

    pub fn set_main(&mut self, id: &str, main: Option<Account>) {
        if let Some(contact) = self.contacts.iter_mut().find(|contact| contact.id == id)
            && main
                .as_ref()
                .is_none_or(|main| contact.accounts.contains(main))
        {
            contact.main = main;
        }
    }
}
