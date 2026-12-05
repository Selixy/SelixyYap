use super::*;
use selixyyap_model::bridges::BridgeCommand;
use selixyyap_model::contacts::{Account, AccountProfile, Book, Known, ProfileSource, Suggestion};
use selixyyap_model::social::Ask;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContactEdit {
    Set(Book),
    CreateFrom(Account),
    Delete(String),
    Link {
        contact: String,
        account: Account,
    },
    Unlink {
        contact: String,
        account: Account,
    },
    Main {
        contact: String,
        account: Option<Account>,
    },
    Rename {
        contact: String,
        name: String,
    },
    Merge(Suggestion),
    Ignore(Suggestion),
}

impl ProfileSource for AppState {
    fn profile(&self, account: &Account) -> Option<AccountProfile> {
        if account.network == Network::Discord {
            let open = self.profile.iter().chain(&self.panel_profile);
            let full = open
                .map(|view| &view.profile)
                .find(|profile| profile.id == account.id);
            let friend = self.friends.iter().find(|friend| friend.id == account.id);
            let name = full
                .map(|full| &full.name)
                .or(friend.map(|friend| &friend.name))?;
            return Some(AccountProfile {
                name: name.clone(),
                avatar: full
                    .and_then(|full| full.avatar.clone())
                    .or_else(|| friend.and_then(|friend| friend.avatar.clone())),
                banner: full.and_then(|full| full.banner.clone()),
                badges: full
                    .map(|full| full.badges.iter().map(|badge| badge.icon.clone()).collect())
                    .unwrap_or_default(),
            });
        }
        let room = self.rooms.iter().find(|room| room.id == account.id)?;
        Some(AccountProfile {
            name: room.name.clone(),
            avatar: room.avatar.clone(),
            ..AccountProfile::default()
        })
    }
}

impl AppState {

    pub fn known_people(&self) -> Vec<Known> {
        let friends = self.friends.iter().map(|friend| Known {
            account: Account::new(Network::Discord, friend.id.clone()),
            name: friend.name.clone(),
        });
        let chats = self
            .rooms
            .iter()
            .filter(|room| room.network.is_bridged() && self.one_to_one_of(room))
            .map(|room| Known {
                account: Account::new(room.network, room.id.clone()),
                name: room.name.clone(),
            });
        friends.chain(chats).collect()
    }

    pub fn friends_listed(&self) -> Vec<Known> {
        let contact = |account: &Account| {
            self.rooms
                .iter()
                .any(|room| room.id == account.id && room.group.contact)
        };
        self.known_people()
            .into_iter()
            .filter(|known| known.account.network == Network::Discord || contact(&known.account))
            .collect()
    }
}

impl Application {
    pub(super) fn contact_edit(&mut self, edit: ContactEdit) -> Vec<Effect> {
        let book = &mut self.state.contacts;
        match edit {
            ContactEdit::Set(kept) => *book = kept,
            ContactEdit::CreateFrom(account) => {
                book.create_from(account);
            }
            ContactEdit::Delete(contact) => book.delete(&contact),
            ContactEdit::Link { contact, account } => book.link(&contact, account),
            ContactEdit::Unlink { contact, account } => book.unlink(&contact, &account),
            ContactEdit::Main { contact, account } => book.set_main(&contact, account),
            ContactEdit::Rename { contact, name } => book.rename(&contact, &name),
            ContactEdit::Merge(found) => book.link(&found.contact, found.account),
            ContactEdit::Ignore(found) => book.ignore(found.account, &found.contact),
        }
        vec![]
    }

    pub(super) fn social_ask(&self, ask: Ask) -> Vec<Effect> {
        let command = match ask {
            Ask::Block {
                network,
                user,
                blocked: true,
            } => BridgeCommand::Block { network, user },
            Ask::Block {
                network,
                user,
                blocked: false,
            } => BridgeCommand::Unblock { network, user },
            Ask::Befriend { network, user } => BridgeCommand::RequestSend { network, user },
            Ask::Answer {
                network,
                id,
                accept: true,
            } => BridgeCommand::RequestAccept { network, id },
            Ask::Answer {
                network,
                id,
                accept: false,
            } => BridgeCommand::RequestDecline { network, id },
        };
        let network = match &command {
            BridgeCommand::Block { network, .. }
            | BridgeCommand::Unblock { network, .. }
            | BridgeCommand::RequestSend { network, .. }
            | BridgeCommand::RequestAccept { network, .. }
            | BridgeCommand::RequestDecline { network, .. } => *network,
            _ => return vec![],
        };
        if !network.is_bridged() || self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Bridge(command))]
    }
}
