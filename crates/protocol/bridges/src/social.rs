use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::{
    BridgeCommand, BridgeEvent,
    actor::{Bridges, Pending},
    commands::name,
    wire::Line,
};
use selixyyap_model::chat::Event;
use selixyyap_model::network::Network;
use selixyyap_model::social::{Capability, SocialEvent};

impl Bridges {
    pub(super) fn social_command(&mut self, command: BridgeCommand) {
        let (network, method, params, capability) = match command {
            BridgeCommand::Block { network, user } => {
                (network, "block", json!({"user": user}), Capability::Block)
            }
            BridgeCommand::Unblock { network, user } => {
                (network, "unblock", json!({"user": user}), Capability::Block)
            }
            BridgeCommand::RequestSend { network, user } => (
                network,
                "request.send",
                json!({"user": user}),
                Capability::Requests,
            ),
            BridgeCommand::RequestAccept { network, id } => (
                network,
                "request.accept",
                json!({"id": id}),
                Capability::Requests,
            ),
            BridgeCommand::RequestDecline { network, id } => (
                network,
                "request.decline",
                json!({"id": id}),
                Capability::Requests,
            ),
            _ => return,
        };
        let mut params = params;
        params["network"] = json!(name(network));
        self.request(network, 
            method,
            params,
            Pending::Social {
                network,
                capability,
            },
        );
    }

    pub(super) fn ask_lists(&mut self, network: Network) {
        let params = json!({"network": name(network)});
        if self.can(network, Capability::Block) {
            self.request(network, 
                "blocklist.list",
                params.clone(),
                Pending::Blocklist { network },
            );
        }
        if self.can(network, Capability::Requests) {
            self.request(network, "request.list", params, Pending::RequestList { network });
        }
    }

    fn can(&self, network: Network, capability: Capability) -> bool {
        self.capabilities
            .get(&network)
            .is_none_or(|listed| listed.contains(&capability))
    }

    pub(super) fn capabilities_said(&mut self, network: Network, line: &Line) {
        let Some(names) = line
            .data
            .as_ref()
            .and_then(|data| data.get("capabilities"))
            .and_then(Value::as_array)
        else {
            return;
        };
        let list: Vec<Capability> = names
            .iter()
            .filter_map(Value::as_str)
            .filter_map(Capability::from_wire)
            .collect();
        self.capabilities
            .insert(network, list.iter().copied().collect::<BTreeSet<_>>());
        self.emit(Event::Bridge(BridgeEvent::Social(
            SocialEvent::Capabilities { network, list },
        )));
    }

    pub(super) fn social_replied(&self, network: Network, capability: Capability, line: &Line) {
        let Some(error) = &line.error else {
            return;
        };
        if error.starts_with("unsupported") {
            self.emit(Event::Bridge(BridgeEvent::Social(
                SocialEvent::Unsupported {
                    network,
                    capability,
                },
            )));
        } else {
            tracing::warn!(%error, ?network, "the sidecar refused a block or a request");
        }
    }
}
