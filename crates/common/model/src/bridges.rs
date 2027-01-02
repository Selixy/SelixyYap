use std::{collections::BTreeMap, path::PathBuf};

use crate::{chat::ChatRoom, network::Network};

pub type Programs = BTreeMap<String, PathBuf>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeCommand {
    Plugins(Programs),
    Link(Network),
    Answer { network: Network, answer: String },
    Unlink(Network),
    Resync(Network),
    Pictures(Vec<String>),
    Media {
        room: String,
        items: Vec<(String, usize)>,
    },
    Trust { room: String, trusted: bool },
    Protect(bool),
    Archive { room: String, archived: bool },
    Leave { room: String },
    Members(String),
    Person(String),
    Block { network: Network, user: String },
    Unblock { network: Network, user: String },
    RequestSend { network: Network, user: String },
    RequestAccept { network: Network, id: String },
    RequestDecline { network: Network, id: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PersonInfo {
    pub handle: String,
    pub about: String,
    pub online: Option<bool>,
    pub last_seen: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskKind {
    Code,
    Captcha,
    Cookies,
    Password,
    PairCode,
    Pin,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BridgeStatus {
    #[default]
    Unlinked,
    Starting,
    Qr(String),
    Ask {
        kind: AskKind,
        prompt: String,
        url: String,
    },
    Failed(String),
    Connecting,
    Connected,
    Disconnected(String),
}

impl BridgeStatus {
    pub fn linked(&self) -> bool {
        matches!(
            self,
            Self::Connecting | Self::Connected | Self::Disconnected(_)
        )
    }

    pub fn linking(&self) -> bool {
        matches!(self, Self::Starting | Self::Qr(_) | Self::Ask { .. })
    }
}

pub enum BridgeEvent {
    Status {
        network: Network,
        status: BridgeStatus,
    },
    Rooms(Vec<ChatRoom>),
    Resynced(Network),
    MediaTrust(std::collections::BTreeSet<String>),
    Person {
        room: String,
        info: Result<PersonInfo, &'static str>,
    },
    Social(crate::social::SocialEvent),
}

pub const OWN_AUTHOR: &str = "You";
