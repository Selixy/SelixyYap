use super::{Account, Contact};
use crate::network::Network;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountProfile {
    pub name: String,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub badges: Vec<String>,
}

pub trait ProfileSource {
    fn profile(&self, account: &Account) -> Option<AccountProfile>;
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub photo: Option<String>,
    pub banner: Option<String>,
    pub badges: Vec<String>,
    pub from: Option<Account>,
}

fn order(contact: &Contact) -> impl Iterator<Item = &Account> {
    let main = contact
        .main
        .as_ref()
        .filter(|main| contact.accounts.contains(main));
    let discord = contact
        .accounts
        .iter()
        .filter(|account| account.network == Network::Discord);
    main.into_iter()
        .chain(discord)
        .chain(contact.accounts.iter())
}

pub fn identity(contact: &Contact, source: &dyn ProfileSource) -> Identity {
    let found = order(contact).find_map(|account| Some((account, source.profile(account)?)));
    let (from, profile) = match found {
        Some((account, profile)) => (Some(account.clone()), profile),
        None => (None, AccountProfile::default()),
    };
    let own = contact.name.clone().filter(|name| !name.trim().is_empty());
    Identity {
        name: own.unwrap_or(profile.name),
        photo: profile.avatar,
        banner: profile.banner,
        badges: profile.badges,
        from,
    }
}
