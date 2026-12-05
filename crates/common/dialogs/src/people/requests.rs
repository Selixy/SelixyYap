use selixyyap_core::{
    application::{Action, AddFriend, AppState},
    i18n::{self, tr},
    network::Network,
    social::{Ask, Capability, Direction},
};

use super::matches_name;

pub struct Waiting {
    pub network: Network,
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub incoming: bool,
}

pub enum Outcome {
    Sending(String),
    Sent(String),
    Failed(String),
}

pub fn waiting_requests(state: &AppState, filter: &str) -> Vec<Waiting> {
    let discord = state
        .friend_requests
        .iter()
        .filter(|request| !request.spam)
        .map(|request| Waiting {
            network: Network::Discord,
            id: request.id.clone(),
            name: request.name.clone(),
            avatar: request.avatar.clone(),
            incoming: request.incoming,
        });
    let others = state.social.requests().map(|(network, request)| Waiting {
        network,
        id: request.entry.id.clone(),
        name: request.entry.name.clone(),
        avatar: request.entry.avatar.clone(),
        incoming: request.direction == Direction::Incoming,
    });
    discord
        .chain(others)
        .filter(|found| matches_name(&found.name, filter))
        .collect()
}

pub fn answer_request(state: &AppState, found: &Waiting, accept: bool) -> Option<Action> {
    let id = found.id.clone();
    if found.network == Network::Discord {
        return Some(if accept {
            Action::Befriend(id)
        } else {
            Action::RemoveFriendRequest(id)
        });
    }
    state
        .social
        .supports(found.network, Capability::Requests)
        .then(|| {
            Action::Social(Ask::Answer {
                network: found.network,
                id,
                accept,
            })
        })
}

pub fn request_outcome(asked: &AddFriend) -> Option<Outcome> {
    Some(match asked {
        AddFriend { sending: true, .. } => Outcome::Sending(tr("common.sending").to_owned()),
        AddFriend {
            outcome: Some(Ok(name)),
            ..
        } => Outcome::Sent(i18n::fill(
            tr("contacts.request.sent_a_friend_request"),
            &[&name],
        )),
        AddFriend {
            outcome: Some(Err(error)),
            ..
        } => Outcome::Failed(error.clone()),
        _ => return None,
    })
}

pub struct Target {
    pub network: Network,
    pub ready: bool,
}

pub fn befriend(network: Network, name: &str) -> Option<Action> {
    let user = name.trim().to_owned();
    if user.is_empty() {
        return None;
    }
    Some(if network == Network::Discord {
        Action::AddFriend(user)
    } else {
        Action::Social(Ask::Befriend { network, user })
    })
}
