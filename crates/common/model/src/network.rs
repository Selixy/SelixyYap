#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Network {
    #[default]
    Discord,
    WhatsApp,
    Messenger,
    Instagram,
    LinkedIn,
}

pub const BRIDGED: [Network; 4] = [
    Network::WhatsApp,
    Network::Messenger,
    Network::Instagram,
    Network::LinkedIn,
];

pub const LARGE_GROUP: u64 = 50;

impl Network {
    pub fn of(id: &str) -> Self {
        if id.starts_with(crate::discord_ids::PREFIX) {
            return Self::Discord;
        }
        BRIDGED
            .into_iter()
            .find(|network| id.starts_with(network.prefix()))
            .unwrap_or(Self::Discord)
    }

    pub const fn is_bridged(self) -> bool {
        !matches!(self, Self::Discord)
    }

    pub const fn syncs_archive(self) -> bool {
        matches!(self, Self::WhatsApp)
    }

    pub const fn leaves_groups(self) -> bool {
        matches!(self, Self::WhatsApp)
    }

    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Discord => crate::discord_ids::PREFIX,
            Self::WhatsApp => "wa:",
            Self::Messenger => "ms:",
            Self::Instagram => "ig:",
            Self::LinkedIn => "li:",
        }
    }

    pub fn from_sidecar(name: &str) -> Option<Self> {
        let name = name.trim_end_matches(':');
        BRIDGED
            .into_iter()
            .find(|network| network.prefix().trim_end_matches(':') == name)
    }

    pub const fn logo_name(self) -> &'static str {
        match self {
            Self::Discord => "discord",
            Self::WhatsApp => "whatsapp",
            Self::Messenger => "messenger",
            Self::Instagram => "instagram",
            Self::LinkedIn => "linkedin",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Discord => "Discord",
            Self::WhatsApp => "WhatsApp",
            Self::Messenger => "Messenger",
            Self::Instagram => "Instagram",
            Self::LinkedIn => "LinkedIn",
        }
    }

    pub const fn capabilities(self) -> Capabilities {
        match self {
            Self::WhatsApp | Self::Messenger | Self::Instagram | Self::LinkedIn => Capabilities {
                forward: false,
                spoilers: false,
                categories: false,
                dm_calls: false,
                pins: false,
                search: false,
                group_dms: false,
                threads: false,
            },
            Self::Discord => Capabilities {
                forward: true,
                spoilers: true,
                categories: true,
                dm_calls: true,
                pins: true,
                search: true,
                group_dms: true,
                threads: true,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Capabilities {
    pub forward: bool,
    pub spoilers: bool,
    pub categories: bool,
    pub dm_calls: bool,
    pub pins: bool,
    pub search: bool,
    pub group_dms: bool,
    pub threads: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_ids_name_their_network() {
        assert_eq!(
            Network::of(&crate::discord_ids::room_id("10", "11")),
            Network::Discord
        );
        assert_eq!(
            Network::of(&crate::discord_ids::room_id(crate::discord_ids::DM_GUILD, "20")),
            Network::Discord
        );
        assert_eq!(
            Network::of(&crate::discord_ids::server_id("10")),
            Network::Discord
        );
        assert_eq!(Network::of(""), Network::Discord);
    }

    #[test]
    fn bridged_ids_name_their_messenger() {
        assert_eq!(Network::of("wa:acc:chat"), Network::WhatsApp);
        assert_eq!(Network::of("ms:acc:chat"), Network::Messenger);
        assert_eq!(Network::of("ig:acc:chat"), Network::Instagram);
        assert_eq!(Network::of("li:acc:chat"), Network::LinkedIn);
        assert_eq!(Network::of("!wa:example.org"), Network::Discord);
        assert_eq!(Network::from_sidecar("wa"), Some(Network::WhatsApp));
        assert_eq!(Network::from_sidecar("li:"), Some(Network::LinkedIn));
        assert_eq!(Network::from_sidecar("fk"), None);
        assert!(Network::Instagram.is_bridged() && !Network::Discord.is_bridged());
    }
}
