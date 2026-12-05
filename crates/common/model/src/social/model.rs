use crate::network::Network;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability {
    Block,
    Requests,
}

impl Capability {
    pub fn from_wire(name: &str) -> Option<Self> {
        match name {
            "block" => Some(Self::Block),
            "requests" => Some(Self::Requests),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub entry: Entry,
    pub direction: Direction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SocialEvent {
    Capabilities {
        network: Network,
        list: Vec<Capability>,
    },
    Blocked {
        network: Network,
        entries: Vec<Entry>,
    },
    BlockUpsert {
        network: Network,
        entry: Entry,
    },
    BlockRemove {
        network: Network,
        id: String,
    },
    Requests {
        network: Network,
        requests: Vec<Request>,
    },
    RequestUpsert {
        network: Network,
        request: Request,
    },
    RequestRemove {
        network: Network,
        id: String,
    },
    Unsupported {
        network: Network,
        capability: Capability,
    },
    Cleared {
        network: Network,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Block {
        network: Network,
        user: String,
        blocked: bool,
    },
    Befriend {
        network: Network,
        user: String,
    },
    Answer {
        network: Network,
        id: String,
        accept: bool,
    },
}
