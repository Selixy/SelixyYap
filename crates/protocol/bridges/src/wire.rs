use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct Line {
    pub id: Option<u64>,
    pub protocol: Option<u64>,
    pub result: Option<Value>,
    pub error: Option<String>,
    pub event: Option<String>,
    pub data: Option<Value>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Chat {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub direct: bool,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub unread: u64,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub members: u64,
    #[serde(default)]
    pub last_message: i64,
    #[serde(default)]
    pub trusted: bool,
    #[serde(default)]
    pub mentions: u64,
    #[serde(default)]
    pub community: bool,
    #[serde(default)]
    pub parent: String,
    #[serde(default)]
    pub announcement: bool,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub position: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Attachment {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub thumb: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct Contact {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub avatar: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    #[serde(default)]
    pub senders: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Message {
    pub id: String,
    #[serde(default)]
    pub chat: String,
    #[serde(default)]
    pub sender: String,
    #[serde(default)]
    pub sender_name: String,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub mentions_me: bool,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub reply_to: String,
    #[serde(default)]
    pub mentions: Vec<Mention>,
    #[serde(default)]
    pub time: i64,
    #[serde(default)]
    pub edited: bool,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    #[serde(default)]
    pub reactions: Vec<Reaction>,
    #[serde(default)]
    pub delivered: Vec<String>,
    #[serde(default)]
    pub read: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Mention {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct Member {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub avatar: String,
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub admin: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct PersonInfo {
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub online: Option<bool>,
    #[serde(default)]
    pub last_seen: i64,
}

#[derive(Debug, Deserialize)]
pub struct Entry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub avatar: String,
}

#[derive(Debug, Deserialize)]
pub struct Request {
    #[serde(flatten)]
    pub entry: Entry,
    #[serde(default)]
    pub direction: String,
}
