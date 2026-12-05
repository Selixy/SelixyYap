use selixyyap_core::{
    application::{Action, AppState},
    chat::RelationshipChange,
    network::Network,
    social::{Ask, Capability},
};

use super::matches_name;

pub struct Banned {
    pub network: Network,
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
}

pub fn blocked_people(state: &AppState, filter: &str) -> Vec<Banned> {
    let discord = state.discord_blocked.iter().map(|who| Banned {
        network: Network::Discord,
        id: who.id.clone(),
        name: who.name.clone(),
        avatar: who.avatar.clone(),
    });
    let others = state.social.blocked().map(|(network, who)| Banned {
        network,
        id: who.id.clone(),
        name: who.name.clone(),
        avatar: who.avatar.clone(),
    });
    discord
        .chain(others)
        .filter(|found| matches_name(&found.name, filter))
        .collect()
}

pub fn unblock(
    state: &AppState,
    network: Network,
    id: String,
    location: &'static str,
) -> Option<Action> {
    if network == Network::Discord {
        return Some(Action::ChangeRelationship {
            user: id,
            change: RelationshipChange::Unblock,
            location,
        });
    }
    state.social.supports(network, Capability::Block).then(|| {
        Action::Social(Ask::Block {
            network,
            user: id,
            blocked: false,
        })
    })
}
