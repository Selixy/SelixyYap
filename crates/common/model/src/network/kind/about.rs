use super::{
    super::{Messenger, known},
    Network,
};
use crate::discord_ids::PREFIX;

impl Network {
    pub fn of(id: &str) -> Self {
        if id.starts_with(PREFIX) {
            return Self::Discord;
        }
        id.split_once(':')
            .and_then(|(prefix, _)| Self::from_prefix(prefix))
            .unwrap_or(Self::Discord)
    }

    pub fn from_prefix(name: &str) -> Option<Self> {
        let name = name.trim_end_matches(':');
        known::find(|known| !known.prefix.is_empty() && known.prefix == name)
    }

    pub const fn is_bridged(self) -> bool {
        !matches!(self, Self::Discord)
    }

    pub fn messenger(self) -> Option<&'static Messenger> {
        match self {
            Self::Discord => None,
            Self::Plugin(place) => known::at(place),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Discord => "Discord",
            Self::Plugin(_) => self.messenger().map_or("", |known| &known.label),
        }
    }
}
