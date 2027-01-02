use super::{super::Network, Messenger};

pub const WA: Network = Network::Plugin(0);
pub const MS: Network = Network::Plugin(1);
pub const IG: Network = Network::Plugin(2);
pub const LI: Network = Network::Plugin(3);

pub(super) fn all() -> Vec<&'static Messenger> {
    ["wa", "ms", "ig", "li"]
        .into_iter()
        .map(|prefix| {
            let whole = prefix == "wa";
            &*Box::leak(Box::new(Messenger {
                plugin: format!("plugin-{prefix}"),
                prefix: prefix.to_owned(),
                label: prefix.to_uppercase(),
                logo: None,
                archives: whole,
                leaves_groups: whole,
            }))
        })
        .collect()
}
