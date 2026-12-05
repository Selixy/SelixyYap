use selixyyap_model::network::{BRIDGED, Network};

pub fn id(network: Network) -> Option<&'static str> {
    Some(match network {
        Network::WhatsApp => "selixy-whatsapp",
        Network::Messenger => "selixy-messenger",
        Network::Instagram => "selixy-instagram",
        Network::LinkedIn => "selixy-linkedin",
        Network::Discord => return None,
    })
}

pub fn program(network: Network) -> Option<&'static str> {
    Some(match network {
        Network::WhatsApp => "selixyyap-whatsapp",
        Network::Messenger => "selixyyap-messenger",
        Network::Instagram => "selixyyap-instagram",
        Network::LinkedIn => "selixyyap-linkedin",
        Network::Discord => return None,
    })
}

pub fn folder(network: Network) -> Option<&'static str> {
    network.prefix().strip_suffix(':')
}

pub fn network_of(id: &str) -> Option<Network> {
    networks().find(|network| self::id(*network) == Some(id))
}

pub fn networks() -> impl Iterator<Item = Network> {
    BRIDGED.into_iter()
}
