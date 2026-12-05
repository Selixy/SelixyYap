use std::collections::{BTreeMap, BTreeSet};

use super::{Capability, Entry, Request, SocialEvent};
use crate::network::Network;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Social {
    blocked: BTreeMap<Network, Vec<Entry>>,
    requests: BTreeMap<Network, Vec<Request>>,
    listed: BTreeMap<Network, BTreeSet<Capability>>,
    unsupported: BTreeSet<(Network, Capability)>,
}

fn upsert<T>(list: &mut Vec<T>, item: T, same: impl Fn(&T) -> bool) {
    match list.iter_mut().find(|known| same(known)) {
        Some(known) => *known = item,
        None => list.push(item),
    }
}

impl Social {
    pub fn apply(&mut self, event: SocialEvent) {
        match event {
            SocialEvent::Capabilities { network, list } => {
                self.listed.insert(network, list.into_iter().collect());
            }
            SocialEvent::Blocked { network, entries } => {
                self.blocked.insert(network, entries);
            }
            SocialEvent::BlockUpsert { network, entry } => {
                let id = entry.id.clone();
                upsert(self.blocked.entry(network).or_default(), entry, |known| {
                    known.id == id
                });
            }
            SocialEvent::BlockRemove { network, id } => {
                self.blocked
                    .entry(network)
                    .or_default()
                    .retain(|known| known.id != id);
            }
            SocialEvent::Requests { network, requests } => {
                self.requests.insert(network, requests);
            }
            SocialEvent::RequestUpsert { network, request } => {
                let id = request.entry.id.clone();
                upsert(
                    self.requests.entry(network).or_default(),
                    request,
                    |known| known.entry.id == id,
                );
            }
            SocialEvent::RequestRemove { network, id } => {
                self.requests
                    .entry(network)
                    .or_default()
                    .retain(|known| known.entry.id != id);
            }
            SocialEvent::Unsupported {
                network,
                capability,
            } => {
                self.unsupported.insert((network, capability));
            }
            SocialEvent::Cleared { network } => {
                self.blocked.remove(&network);
                self.requests.remove(&network);
                self.listed.remove(&network);
                self.unsupported.retain(|(known, _)| *known != network);
            }
        }
    }

    pub fn supports(&self, network: Network, capability: Capability) -> bool {
        !self.unsupported.contains(&(network, capability))
            && self
                .listed
                .get(&network)
                .is_none_or(|list| list.contains(&capability))
    }

    pub fn blocked(&self) -> impl Iterator<Item = (Network, &Entry)> {
        self.blocked
            .iter()
            .flat_map(|(network, list)| list.iter().map(|entry| (*network, entry)))
    }

    pub fn requests(&self) -> impl Iterator<Item = (Network, &Request)> {
        self.requests
            .iter()
            .flat_map(|(network, list)| list.iter().map(|request| (*network, request)))
    }
}
