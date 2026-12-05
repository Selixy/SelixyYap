use super::{
    BridgeEvent,
    actor::Bridges,
    incoming::{data, field, network_of},
    members::parse,
    translate::picture_address,
    wire::{self, Line},
};
use selixyyap_model::chat::Event;
use selixyyap_model::network::Network;
use selixyyap_model::social::{self, Capability, Direction, SocialEvent};

fn entry(wire: wire::Entry) -> social::Entry {
    social::Entry {
        avatar: picture_address(&wire.avatar),
        id: wire.id,
        name: wire.name,
    }
}

fn request(wire: wire::Request) -> social::Request {
    let direction = if wire.direction == "out" {
        Direction::Outgoing
    } else {
        Direction::Incoming
    };
    social::Request {
        entry: entry(wire.entry),
        direction,
    }
}

impl Bridges {
    pub(super) fn blocklist_replied(&mut self, network: Network, line: &Line) {
        match parse::<Vec<wire::Entry>>(line) {
            Ok(list) => {
                let entries = list.into_iter().map(entry).collect();
                self.emit(Event::Bridge(BridgeEvent::Social(SocialEvent::Blocked {
                    network,
                    entries,
                })));
            }
            Err(_) => self.social_replied(network, Capability::Block, line),
        }
    }

    pub(super) fn requests_replied(&mut self, network: Network, line: &Line) {
        match parse::<Vec<wire::Request>>(line) {
            Ok(list) => {
                let requests = list.into_iter().map(request).collect();
                self.emit(Event::Bridge(BridgeEvent::Social(SocialEvent::Requests {
                    network,
                    requests,
                })));
            }
            Err(_) => self.social_replied(network, Capability::Requests, line),
        }
    }

    pub(super) fn social_event(&self, event: &str, line: &Line) {
        let Some(network) = network_of(line) else {
            return;
        };
        let id = field(line, "id");
        let event = match event {
            "blocklist.upsert" => data::<wire::Entry>(line).map(|wire| SocialEvent::BlockUpsert {
                network,
                entry: entry(wire),
            }),
            "blocklist.remove" => Some(SocialEvent::BlockRemove { network, id }),
            "request.upsert" => {
                data::<wire::Request>(line).map(|wire| SocialEvent::RequestUpsert {
                    network,
                    request: request(wire),
                })
            }
            "request.remove" => Some(SocialEvent::RequestRemove { network, id }),
            _ => None,
        };
        if let Some(event) = event {
            self.emit(Event::Bridge(BridgeEvent::Social(event)));
        }
    }
}
