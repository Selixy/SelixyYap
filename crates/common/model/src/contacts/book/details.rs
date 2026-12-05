use super::Book;
use crate::contacts::{Account, Contact};

impl Book {
    pub fn rename(&mut self, id: &str, name: &str) {
        if let Some(contact) = self.contacts.iter_mut().find(|contact| contact.id == id) {
            contact.name = Some(name.trim().to_owned()).filter(|name| !name.is_empty());
        }
    }

    pub fn get(&self, id: &str) -> Option<&Contact> {
        self.contacts.iter().find(|contact| contact.id == id)
    }

    pub fn holding(&self, account: &Account) -> Option<&Contact> {
        self.contacts
            .iter()
            .find(|contact| contact.accounts.contains(account))
    }

    pub fn ignore(&mut self, account: Account, id: &str) {
        let refused = (account, id.to_owned());
        if !self.ignored.contains(&refused) {
            self.ignored.push(refused);
        }
    }
}
