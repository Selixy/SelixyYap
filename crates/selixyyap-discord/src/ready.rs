use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use serde_json::Value;

use crate::{
    client,
    forum::{self, Forum, GUILD_FORUM, GUILD_MEDIA},
    notifications::{Level, Mute},
};

const PICTURE_SIZE: u32 = 128;

const GUILD_TEXT: u64 = 0;
const DM: u64 = 1;
const GUILD_VOICE: u64 = 2;
const GROUP_DM: u64 = 3;
const GUILD_CATEGORY: u64 = 4;
const GUILD_ANNOUNCEMENT: u64 = 5;
pub const ANNOUNCEMENT_THREAD: u64 = 10;
pub const PUBLIC_THREAD: u64 = 11;
pub const PRIVATE_THREAD: u64 = 12;
const GUILD_STAGE_VOICE: u64 = 13;

pub mod permission {
    pub const CREATE_INSTANT_INVITE: u64 = 1 << 0;
    pub const KICK_MEMBERS: u64 = 1 << 1;
    pub const BAN_MEMBERS: u64 = 1 << 2;
    pub const ADMINISTRATOR: u64 = 1 << 3;
    pub const MANAGE_CHANNELS: u64 = 1 << 4;
    pub const MANAGE_GUILD: u64 = 1 << 5;
    pub const ADD_REACTIONS: u64 = 1 << 6;
    pub const VIEW_AUDIT_LOG: u64 = 1 << 7;
    pub const MANAGE_MESSAGES: u64 = 1 << 13;
    pub const VIEW_CHANNEL: u64 = 1 << 10;
    pub const SEND_MESSAGES: u64 = 1 << 11;
    pub const READ_MESSAGE_HISTORY: u64 = 1 << 16;
    pub const MENTION_EVERYONE: u64 = 1 << 17;
    pub const VIEW_GUILD_ANALYTICS: u64 = 1 << 19;
    pub const CONNECT: u64 = 1 << 20;
    pub const SPEAK: u64 = 1 << 21;
    pub const MUTE_MEMBERS: u64 = 1 << 22;
    pub const DEAFEN_MEMBERS: u64 = 1 << 23;
    pub const MOVE_MEMBERS: u64 = 1 << 24;
    pub const CHANGE_NICKNAME: u64 = 1 << 26;
    pub const MANAGE_NICKNAMES: u64 = 1 << 27;
    pub const MANAGE_ROLES: u64 = 1 << 28;
    pub const MANAGE_WEBHOOKS: u64 = 1 << 29;
    pub const MANAGE_GUILD_EXPRESSIONS: u64 = 1 << 30;
    pub const USE_EXTERNAL_EMOJIS: u64 = 1 << 18;
    pub const MANAGE_EVENTS: u64 = 1 << 33;
    pub const MANAGE_THREADS: u64 = 1 << 34;
    pub const CREATE_PUBLIC_THREADS: u64 = 1 << 35;
    pub const CREATE_PRIVATE_THREADS: u64 = 1 << 36;
    pub const USE_EXTERNAL_STICKERS: u64 = 1 << 37;
    pub const SEND_MESSAGES_IN_THREADS: u64 = 1 << 38;
    pub const MODERATE_MEMBERS: u64 = 1 << 40;
    pub const USE_SOUNDBOARD: u64 = 1 << 42;
    pub const CREATE_GUILD_EXPRESSIONS: u64 = 1 << 43;
    pub const CREATE_EVENTS: u64 = 1 << 44;
    pub const USE_EXTERNAL_SOUNDS: u64 = 1 << 45;
    pub const SEND_POLLS: u64 = 1 << 49;
    pub const PIN_MESSAGES: u64 = 1 << 51;
    pub const BYPASS_SLOWMODE: u64 = 1 << 52;
    pub const ALL: u64 = u64::MAX;
    pub const SETTINGS: u64 = MANAGE_GUILD
        | MANAGE_ROLES
        | ADMINISTRATOR
        | BAN_MEMBERS
        | MANAGE_NICKNAMES
        | CREATE_GUILD_EXPRESSIONS
        | MANAGE_GUILD_EXPRESSIONS
        | MANAGE_WEBHOOKS
        | VIEW_AUDIT_LOG
        | VIEW_GUILD_ANALYTICS;
}

use permission::{
    ADMINISTRATOR, CONNECT, MANAGE_THREADS, MENTION_EVERYONE, SEND_MESSAGES,
    SEND_MESSAGES_IN_THREADS, VIEW_CHANNEL,
};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Timeout {
    pub user: String,
    pub until: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    #[serde(default)]
    pub tag: Option<crate::message::Tag>,
    pub member_count: Option<u64>,
    pub text_channels: Vec<Channel>,
    pub voice_channels: Vec<Channel>,
    #[serde(default)]
    pub threads: Vec<Channel>,
    pub categories: Arc<HashMap<String, Category>>,
    pub owner_id: Option<String>,
    pub roles: Arc<HashMap<String, u64>>,
    pub role_names: Arc<HashMap<String, String>>,
    pub role_colors: Arc<HashMap<String, (i64, u32)>>,
    #[serde(default)]
    pub role_icons: Arc<HashMap<String, Arc<str>>>,
    pub role_positions: Arc<HashMap<String, i64>>,
    pub mentionable_roles: Arc<HashSet<String>>,
    #[serde(default)]
    pub managed_roles: Arc<HashSet<String>>,
    #[serde(default)]
    pub default_level: Level,
    #[serde(default)]
    pub forwarding_disabled: bool,
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub community: bool,
    #[serde(default)]
    pub onboarding: bool,
    #[serde(default)]
    pub rules_channel: Option<String>,
    #[serde(default)]
    pub afk_channel: Option<String>,
    #[serde(default)]
    pub my_timeout: Option<Timeout>,
    pub premium_tier: u8,
    #[serde(default)]
    pub age_restricted: bool,
    #[serde(default)]
    pub role_icons_allowed: bool,
    pub activity_feed: Option<bool>,
    #[serde(default)]
    pub mfa_level: u8,
    pub emojis: Arc<Vec<Emoji>>,
    #[serde(default)]
    pub stickers: Arc<Vec<crate::stickers::Sticker>>,
    #[serde(default)]
    pub events: Arc<Vec<ScheduledEvent>>,
    #[serde(default)]
    pub boosts: u32,
    #[serde(default)]
    pub boost_bar: bool,
    pub joined_at: Option<String>,
    #[serde(skip)]
    pub unavailable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Emoji {
    pub id: String,
    pub name: String,
    pub animated: bool,
    pub available: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ScheduledEvent {
    pub id: String,
    pub name: String,
    pub start: String,
    pub end: Option<String>,
    pub status: u8,
    pub location: Option<String>,
    pub channel: Option<String>,
    pub interested: u64,
}

impl ScheduledEvent {
    pub fn parse(value: &Value) -> Option<Self> {
        Some(Self {
            id: value["id"].as_str()?.to_owned(),
            name: value["name"].as_str()?.to_owned(),
            start: value["scheduled_start_time"].as_str()?.to_owned(),
            end: value["scheduled_end_time"].as_str().map(str::to_owned),
            status: value["status"]
                .as_u64()
                .map_or(1, |status| u8::try_from(status).unwrap_or(1)),
            location: value["entity_metadata"]["location"]
                .as_str()
                .map(str::to_owned),
            channel: value["channel_id"].as_str().map(str::to_owned),
            interested: value["user_count"].as_u64().unwrap_or(0),
        })
    }

    pub fn counts(&self) -> bool {
        matches!(self.status, 1 | 2)
    }
}

pub fn scheduled_events(list: &Value) -> Vec<ScheduledEvent> {
    let mut events: Vec<ScheduledEvent> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(ScheduledEvent::parse)
        .filter(ScheduledEvent::counts)
        .collect();
    events.sort_by(|a, b| a.start.cmp(&b.start));
    events
}

pub fn emojis(list: &Value) -> Vec<Emoji> {
    let mut emojis: Vec<Emoji> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|emoji| {
            Some(Emoji {
                id: emoji["id"].as_str()?.to_owned(),
                name: emoji["name"].as_str()?.to_owned(),
                animated: emoji["animated"].as_bool().unwrap_or(false),
                available: emoji["available"].as_bool().unwrap_or(true),
            })
        })
        .collect();
    emojis.sort_by_key(|emoji| emoji.name.to_lowercase());
    emojis
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Channel {
    #[serde(default)]
    pub channel_type: Option<u8>,
    pub id: String,
    pub name: String,
    pub position: i64,
    pub parent: Option<String>,
    #[serde(default)]
    pub topic: Option<Arc<str>>,
    pub overwrites: Arc<Vec<Overwrite>>,
    #[serde(default)]
    pub thread: Option<Box<Thread>>,
    #[serde(default)]
    pub announcement: bool,
    #[serde(default)]
    pub archive_after: u16,
    #[serde(default)]
    pub forum: Option<Box<Forum>>,
    #[serde(default)]
    pub slowmode: u32,
    #[serde(default)]
    pub stage: bool,
    #[serde(default)]
    pub media: bool,
    #[serde(default)]
    pub nsfw: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Thread {
    pub owner: Option<String>,
    pub private: bool,
    pub archived: bool,
    pub locked: bool,
    pub joined: bool,
    pub mute: Mute,
    pub level: Option<Level>,
    pub messages: u64,
    #[serde(default)]
    pub last_message: u64,
    #[serde(default)]
    pub archive_after: u16,
    #[serde(default)]
    pub archive_changed: u64,
    #[serde(default)]
    pub members: u32,
    #[serde(default)]
    pub member_preview: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(skip)]
    pub recent: Option<Arc<Recent>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recent {
    pub id: u64,
    pub author: String,
    pub content: String,
}

pub const RECENT_TEXT: usize = 200;

pub const MEMBER_PREVIEW: usize = 3;

pub fn member_preview(ids: &Value) -> Option<Vec<String>> {
    Some(
        ids.as_array()?
            .iter()
            .filter_map(Value::as_str)
            .take(MEMBER_PREVIEW)
            .map(str::to_owned)
            .collect(),
    )
}

impl Recent {
    pub fn of(message: &Value) -> Option<Self> {
        let mut content = message["content"].as_str().unwrap_or_default().to_owned();
        if content.len() > RECENT_TEXT {
            let mut end = RECENT_TEXT;
            while !content.is_char_boundary(end) {
                end -= 1;
            }
            content.truncate(end);
        }
        Some(Self {
            id: snowflake(message["id"].as_str()?),
            author: message["author"]["id"].as_str()?.to_owned(),
            content,
        })
    }
}

fn snowflake(id: &str) -> u64 {
    id.parse().unwrap_or_default()
}

const THREAD_ALL_MESSAGES: u64 = 1 << 1;
const THREAD_ONLY_MENTIONS: u64 = 1 << 2;
const THREAD_NO_MESSAGES: u64 = 1 << 3;

impl Thread {
    pub fn join(&mut self, member: &Value) {
        self.joined = true;
        self.mute = Mute::read(member);
        let flags = member["flags"].as_u64().unwrap_or_default();
        self.level = if flags & THREAD_ALL_MESSAGES != 0 {
            Some(Level::All)
        } else if flags & THREAD_ONLY_MENTIONS != 0 {
            Some(Level::Mentions)
        } else if flags & THREAD_NO_MESSAGES != 0 {
            Some(Level::Nothing)
        } else {
            None
        };
    }

    pub fn leave(&mut self) {
        self.joined = false;
        self.mute = Mute::default();
        self.level = None;
    }

    pub fn sent(&mut self, message: &Value) {
        let Some(recent) = Recent::of(message).filter(|recent| recent.id >= self.last_message)
        else {
            return;
        };
        self.last_message = recent.id;
        self.recent = Some(Arc::new(recent));
    }

    pub fn quiet_at(&self, id: &str) -> u64 {
        if self.archive_after == 0 {
            return u64::MAX;
        }
        let newest = match self.last_message {
            0 => snowflake(id),
            last => last,
        };
        let newest = (newest >> 22) + crate::message::DISCORD_EPOCH_MS;
        newest.max(self.archive_changed) + u64::from(self.archive_after) * 60_000
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub id: String,
    pub position: i64,
    pub parent: Option<Option<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Category {
    pub name: String,
    pub position: i64,
    #[serde(default)]
    pub overwrites: Arc<Vec<Overwrite>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Access {
    #[default]
    Join,
    Locked,
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Deletes {
    #[default]
    Own,
    Any,
    None,
}

impl Deletes {
    pub fn allow(self, message: &crate::message::Message, me: &str) -> bool {
        !message.undeletable
            && match self {
                Deletes::Any => true,
                Deletes::Own => message.author_id == me || message.invoker.as_deref() == Some(me),
                Deletes::None => false,
            }
    }
}

pub const PRIVATE: &str = "@me";

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Private {
    pub id: String,
    pub group: bool,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub recipients: Vec<String>,
    pub owner: Option<String>,
    pub request: bool,
    pub spam: bool,
}

pub fn private_channel(channel: &Value) -> Option<Private> {
    let group = match channel["type"].as_u64() {
        Some(DM) => false,
        Some(GROUP_DM) => true,
        _ => return None,
    };
    let spam = channel["is_spam"] == true;
    let id = channel["id"].as_str()?.to_owned();
    let recipients = match channel["recipient_ids"].as_array() {
        Some(ids) => ids
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        None => channel["recipients"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|user| user["id"].as_str().map(str::to_owned))
            .collect(),
    };
    Some(Private {
        group,
        name: channel["name"]
            .as_str()
            .filter(|name| !name.is_empty())
            .map(str::to_owned),
        icon: channel["icon"].as_str().map(|hash| {
            format!(
                "{}/channel-icons/{id}/{hash}.webp?size={PICTURE_SIZE}",
                cdn()
            )
        }),
        recipients,
        owner: group
            .then(|| channel["owner_id"].as_str().map(str::to_owned))
            .flatten(),
        request: spam || channel["is_message_request"] == true,
        spam,
        id,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Overwrite {
    pub id: String,
    pub member: bool,
    pub allow: u64,
    pub deny: u64,
}

impl Server {
    pub fn put_event(&mut self, event: ScheduledEvent, deleted: bool) {
        let events = Arc::make_mut(&mut self.events);
        events.retain(|known| known.id != event.id);
        if !deleted && event.counts() {
            events.push(event);
            events.sort_by(|a, b| a.start.cmp(&b.start));
        }
    }

    pub fn readers(&self, channel: &str) -> String {
        let Some(mut channel) = self.channel(channel) else {
            return format!("channel:{channel}");
        };
        if let Some(parent) = channel.thread.as_ref().and_then(|_| self.parent(channel)) {
            channel = parent;
        }
        let everyone_sees = self
            .roles
            .get(&self.id)
            .is_none_or(|permissions| permissions & VIEW_CHANNEL != 0);
        let hidden = channel
            .overwrites
            .iter()
            .any(|overwrite| overwrite.deny & VIEW_CHANNEL != 0);
        if everyone_sees && !hidden {
            return "everyone".into();
        }
        let mut readers: Vec<String> = channel
            .overwrites
            .iter()
            .filter_map(|overwrite| {
                if overwrite.allow & VIEW_CHANNEL != 0 {
                    Some(format!("allow:{}", overwrite.id))
                } else if overwrite.deny & VIEW_CHANNEL != 0 {
                    Some(format!("deny:{}", overwrite.id))
                } else {
                    None
                }
            })
            .collect();
        readers.sort();
        murmur3(readers.join(",").as_bytes()).to_string()
    }

    pub fn access(&self, channel: &Channel, user: &str, roles: &[String]) -> Access {
        if self.roles.is_empty() {
            return Access::Join;
        }
        let permissions = self.channel_permissions(channel, user, roles);
        if let Some(thread) = &channel.thread {
            let manages = permissions & MANAGE_THREADS != 0;
            return if permissions & VIEW_CHANNEL == 0
                || thread.private && !thread.joined && !manages
            {
                Access::Hidden
            } else if permissions & SEND_MESSAGES_IN_THREADS == 0 || thread.locked && !manages {
                Access::Locked
            } else {
                Access::Join
            };
        }
        let act = if self.text_channels.iter().any(|text| text.id == channel.id) {
            SEND_MESSAGES
        } else {
            CONNECT
        };
        if permissions & VIEW_CHANNEL == 0 {
            Access::Hidden
        } else if permissions & act == 0 {
            Access::Locked
        } else {
            Access::Join
        }
    }

    pub fn private(&self, channel: &Channel) -> bool {
        let everyone = channel
            .overwrites
            .iter()
            .find(|overwrite| !overwrite.member && overwrite.id == self.id);
        if everyone.is_some_and(|overwrite| overwrite.deny & VIEW_CHANNEL != 0) {
            return true;
        }
        let voice = self
            .voice_channels
            .iter()
            .any(|voice| voice.id == channel.id);
        voice
            && self.roles.get(&self.id).is_some_and(|base| {
                let connects =
                    everyone.map_or(*base, |overwrite| *base & !overwrite.deny | overwrite.allow);
                connects & CONNECT == 0
            })
    }

    pub fn may_send(&self, channel: &Channel, user: &str, roles: &[String]) -> bool {
        self.roles.is_empty() || self.channel_permissions(channel, user, roles) & SEND_MESSAGES != 0
    }

    pub fn slowed(&self, channel: &Channel, user: &str, roles: &[String]) -> bool {
        use permission::{BYPASS_SLOWMODE, MANAGE_CHANNELS, MANAGE_MESSAGES};
        channel.slowmode > 0
            && self.channel_permissions(channel, user, roles)
                & (BYPASS_SLOWMODE | MANAGE_MESSAGES | MANAGE_CHANNELS)
                == 0
    }

    pub fn forwards_from(&self, channel: &Channel, user: &str, roles: &[String]) -> bool {
        !self.forwarding_disabled
            && (self.roles.is_empty()
                || self.channel_permissions(channel, user, roles)
                    & permission::READ_MESSAGE_HISTORY
                    != 0)
    }

    pub fn deletes(&self, channel: &Channel, user: &str, roles: &[String]) -> Deletes {
        let permissions = self.channel_permissions(channel, user, roles);
        let reopens = SEND_MESSAGES | SEND_MESSAGES_IN_THREADS;
        match &channel.thread {
            Some(thread)
                if thread.archived
                    && (thread.locked
                        || !self.roles.is_empty() && permissions & reopens != reopens) =>
            {
                Deletes::None
            }
            _ if permissions & permission::MANAGE_MESSAGES != 0 => Deletes::Any,
            _ => Deletes::Own,
        }
    }

    pub fn put_channel(&mut self, channel: &Value) {
        let Some(id) = channel["id"].as_str() else {
            return;
        };
        if is_thread(channel) {
            self.put_thread(channel);
            return;
        }
        self.forget(id);
        self.add_channel(channel);
        self.sort_channels();
    }

    fn add_channel(&mut self, channel: &Value) {
        let Some(id) = channel["id"].as_str() else {
            return;
        };
        match channel["type"].as_u64() {
            Some(GUILD_TEXT | GUILD_ANNOUNCEMENT | GUILD_FORUM | GUILD_MEDIA) => {
                if let Some(channel) = parse_channel(channel) {
                    self.text_channels.push(channel);
                }
            }
            Some(GUILD_VOICE | GUILD_STAGE_VOICE) => {
                if let Some(channel) = parse_channel(channel) {
                    self.voice_channels.push(channel);
                }
            }
            Some(GUILD_CATEGORY) => {
                Arc::make_mut(&mut self.categories).insert(
                    id.to_owned(),
                    Category {
                        name: channel["name"].as_str().unwrap_or_default().to_owned(),
                        position: channel["position"].as_i64().unwrap_or_default(),
                        overwrites: Arc::new(overwrites(channel)),
                    },
                );
            }
            _ => {}
        }
    }

    pub fn place(&mut self, placements: &[Placement]) -> Vec<Placement> {
        let mut was = Vec::with_capacity(placements.len());
        for placement in placements {
            let id = placement.id.as_str();
            if let Some(channel) = self
                .text_channels
                .iter_mut()
                .chain(&mut self.voice_channels)
                .find(|channel| channel.id == id)
            {
                was.push(Placement {
                    id: id.to_owned(),
                    position: std::mem::replace(&mut channel.position, placement.position),
                    parent: placement
                        .parent
                        .clone()
                        .map(|parent| std::mem::replace(&mut channel.parent, parent)),
                });
            } else if self.categories.contains_key(id)
                && let Some(category) = Arc::make_mut(&mut self.categories).get_mut(id)
            {
                was.push(Placement {
                    id: id.to_owned(),
                    position: std::mem::replace(&mut category.position, placement.position),
                    parent: None,
                });
            }
        }
        self.sort_channels();
        was
    }

    pub fn remove_channel(&mut self, id: &str) {
        self.forget(id);
        self.threads
            .retain(|thread| thread.id != id && thread.parent.as_deref() != Some(id));
    }

    fn forget(&mut self, id: &str) {
        self.text_channels.retain(|channel| channel.id != id);
        self.voice_channels.retain(|channel| channel.id != id);
        if self.categories.contains_key(id) {
            Arc::make_mut(&mut self.categories).remove(id);
        }
    }

    pub fn put_thread(&mut self, value: &Value) {
        let Some(mut thread) = parse_thread(value) else {
            return;
        };
        let known = self.threads.iter().position(|known| known.id == thread.id);
        if let Some(known) = known.map(|at| self.threads.remove(at))
            && let Some(was) = known.thread
            && let Some(details) = thread.thread.as_deref_mut()
        {
            if !details.joined {
                details.joined = was.joined;
                details.mute = was.mute;
                details.level = was.level;
            }
            details.messages = details.messages.max(was.messages);
            if was.last_message >= details.last_message {
                details.last_message = was.last_message;
                details.recent = was.recent;
            }
            if details.member_preview.is_empty() {
                details.member_preview = was.member_preview;
            }
            if details.archive_after == 0 {
                details.archive_after = was.archive_after;
            }
            if details.archive_changed == 0 {
                details.archive_changed = was.archive_changed;
            }
        }
        let order = |channel: &Channel| std::cmp::Reverse(channel.id.parse::<u64>().unwrap_or(0));
        let at = self
            .threads
            .partition_point(|known| order(known) < order(&thread));
        self.threads.insert(at, thread);
    }

    pub fn thread_mut(&mut self, id: &str) -> Option<&mut Thread> {
        self.threads
            .iter_mut()
            .find(|thread| thread.id == id)?
            .thread
            .as_deref_mut()
    }

    pub fn channel(&self, id: &str) -> Option<&Channel> {
        self.text_channels
            .iter()
            .chain(&self.voice_channels)
            .chain(&self.threads)
            .find(|channel| channel.id == id)
    }

    pub fn parent(&self, thread: &Channel) -> Option<&Channel> {
        let parent = thread.parent.as_deref()?;
        self.text_channels
            .iter()
            .find(|channel| channel.id == parent)
    }

    pub fn category(&self, channel: &Channel) -> Option<&Category> {
        let channel = match &channel.thread {
            Some(_) => self.parent(channel)?,
            None => channel,
        };
        self.categories.get(channel.parent.as_ref()?)
    }

    pub fn category_order(&self, channel: &Channel) -> (bool, i64, String) {
        match self.category(channel) {
            Some(category) => (
                true,
                category.position,
                channel.parent.clone().unwrap_or_default(),
            ),
            None => (false, 0, String::new()),
        }
    }

    fn sort_channels(&mut self) {
        let text = self.order(&self.text_channels);
        let voice = self.order(&self.voice_channels);
        permute(&mut self.text_channels, text);
        permute(&mut self.voice_channels, voice);
    }

    fn order(&self, channels: &[Channel]) -> Vec<usize> {
        let mut keys: Vec<_> = channels
            .iter()
            .enumerate()
            .map(|(at, channel)| {
                let category = self
                    .category(channel)
                    .map(|category| (category.position, channel.parent.as_deref()));
                (category, channel.position, channel.id.as_str(), at)
            })
            .collect();
        keys.sort_unstable();
        keys.into_iter().map(|(.., at)| at).collect()
    }

    pub fn channel_name(&self, id: &str) -> Option<&str> {
        self.channel(id).map(|channel| channel.name.as_str())
    }

    pub fn server_permissions(&self, user: &str, roles: &[String]) -> u64 {
        self.timed_out(user, self.role_permissions(user, roles))
    }

    fn role_permissions(&self, user: &str, roles: &[String]) -> u64 {
        if self.owner_id.as_deref() == Some(user) {
            return permission::ALL;
        }
        let mut base = self.roles.get(&self.id).copied().unwrap_or_default();
        for role in roles {
            base |= self.roles.get(role).copied().unwrap_or_default();
        }
        if base & ADMINISTRATOR != 0 {
            return permission::ALL;
        }
        base
    }

    pub fn channel_permissions(&self, channel: &Channel, user: &str, roles: &[String]) -> u64 {
        let overwrites = match &channel.thread {
            Some(_) => self
                .parent(channel)
                .map_or(&channel.overwrites, |parent| &parent.overwrites),
            None => &channel.overwrites,
        };
        self.overwritten(overwrites, user, roles)
    }

    pub fn category_permissions(
        &self,
        category: &str,
        user: &str,
        roles: &[String],
    ) -> Option<u64> {
        let category = self.categories.get(category)?;
        Some(self.overwritten(&category.overwrites, user, roles))
    }

    pub fn overwritten(&self, overwrites: &[Overwrite], user: &str, roles: &[String]) -> u64 {
        let mut permissions = self.role_permissions(user, roles);
        if permissions == permission::ALL {
            return permissions;
        }
        let mut apply = |allow: u64, deny: u64| {
            permissions &= !deny;
            permissions |= allow;
        };
        if let Some(everyone) = overwrites
            .iter()
            .find(|overwrite| !overwrite.member && overwrite.id == self.id)
        {
            apply(everyone.allow, everyone.deny);
        }
        let (allow, deny) = overwrites
            .iter()
            .filter(|overwrite| !overwrite.member && roles.contains(&overwrite.id))
            .fold((0, 0), |(allow, deny), overwrite| {
                (allow | overwrite.allow, deny | overwrite.deny)
            });
        apply(allow, deny);
        if let Some(member) = overwrites
            .iter()
            .find(|overwrite| overwrite.member && overwrite.id == user)
        {
            apply(member.allow, member.deny);
        }
        self.timed_out(user, permissions)
    }

    fn timed_out(&self, user: &str, permissions: u64) -> u64 {
        match &self.my_timeout {
            Some(timeout) if timeout.user == user && permissions != permission::ALL => {
                permissions & (VIEW_CHANNEL | permission::READ_MESSAGE_HISTORY)
            }
            _ => permissions,
        }
    }

    pub fn top_position(&self, roles: &[String]) -> i64 {
        roles
            .iter()
            .filter_map(|role| self.role_positions.get(role))
            .copied()
            .max()
            .unwrap_or_default()
    }

    pub fn outranks(
        &self,
        me: &str,
        my_roles: &[String],
        target: &str,
        target_roles: &[String],
    ) -> bool {
        let owner = self.owner_id.as_deref();
        if me == target || owner == Some(target) {
            return false;
        }
        owner == Some(me) || self.top_position(my_roles) > self.top_position(target_roles)
    }

    pub fn may_grant(&self, me: &str, my_roles: &[String], role: &str) -> bool {
        let Some(position) = self.role_positions.get(role) else {
            return false;
        };
        if role == self.id || self.managed_roles.contains(role) {
            return false;
        }
        if self.owner_id.as_deref() == Some(me) {
            return true;
        }
        self.server_permissions(me, my_roles) & permission::MANAGE_ROLES != 0
            && self.top_position(my_roles) > *position
    }
}

fn bits(value: &Value) -> u64 {
    value
        .as_str()
        .and_then(|bits| bits.parse().ok())
        .or_else(|| value.as_u64())
        .unwrap_or_default()
}

pub fn role(role: &Value) -> Option<(String, u64)> {
    Some((role["id"].as_str()?.to_owned(), bits(&role["permissions"])))
}

impl Server {
    pub fn put_role(&mut self, value: &Value) {
        if let Some((id, permissions)) = role(value) {
            if let Some(name) = value["name"].as_str() {
                Arc::make_mut(&mut self.role_names).insert(id.clone(), name.to_owned());
            }
            if value["managed"].as_bool() == Some(true) {
                Arc::make_mut(&mut self.managed_roles).insert(id.clone());
            } else {
                Arc::make_mut(&mut self.managed_roles).remove(&id);
            }
            if value["mentionable"].as_bool() == Some(true) {
                Arc::make_mut(&mut self.mentionable_roles).insert(id.clone());
            } else {
                Arc::make_mut(&mut self.mentionable_roles).remove(&id);
            }
            match value["icon"].as_str().filter(|hash| !hash.is_empty()) {
                Some(hash) => {
                    Arc::make_mut(&mut self.role_icons)
                        .insert(id.clone(), role_icon(&id, hash).into());
                }
                None => {
                    Arc::make_mut(&mut self.role_icons).remove(&id);
                }
            }
            Arc::make_mut(&mut self.role_positions)
                .insert(id.clone(), value["position"].as_i64().unwrap_or_default());
            match value["color"].as_u64().filter(|color| *color != 0) {
                Some(color) => {
                    let position = value["position"].as_i64().unwrap_or_default();
                    Arc::make_mut(&mut self.role_colors)
                        .insert(id.clone(), (position, color as u32));
                }
                None => {
                    Arc::make_mut(&mut self.role_colors).remove(&id);
                }
            }
            Arc::make_mut(&mut self.roles).insert(id, permissions);
        }
    }

    pub fn remove_role(&mut self, id: &str) {
        Arc::make_mut(&mut self.roles).remove(id);
        Arc::make_mut(&mut self.role_names).remove(id);
        Arc::make_mut(&mut self.role_colors).remove(id);
        Arc::make_mut(&mut self.role_icons).remove(id);
        Arc::make_mut(&mut self.role_positions).remove(id);
        Arc::make_mut(&mut self.mentionable_roles).remove(id);
        Arc::make_mut(&mut self.managed_roles).remove(id);
    }

    pub fn may_mention_everyone(&self, channel: &Channel, user: &str, roles: &[String]) -> bool {
        !self.roles.is_empty()
            && self.channel_permissions(channel, user, roles) & MENTION_EVERYONE != 0
    }

    pub fn mentionable(&self, everyone: bool) -> Vec<(String, String, Option<u32>)> {
        let mut roles: Vec<_> = self
            .role_names
            .iter()
            .filter(|(id, _)| **id != self.id && (everyone || self.mentionable_roles.contains(*id)))
            .map(|(id, name)| {
                let position = self.role_positions.get(id).copied().unwrap_or_default();
                let color = self.role_colors.get(id).map(|(_, color)| *color);
                (std::cmp::Reverse(position), id.clone(), name.clone(), color)
            })
            .collect();
        roles.sort();
        roles
            .into_iter()
            .map(|(_, id, name, color)| (id, name, color))
            .collect()
    }

    pub fn named_roles(&self, roles: &[String]) -> Vec<(String, Option<u32>)> {
        let mut named: Vec<_> = roles
            .iter()
            .filter(|role| **role != self.id)
            .filter_map(|role| {
                let name = self.role_names.get(role)?;
                let position = self.role_positions.get(role).copied().unwrap_or_default();
                let color = self.role_colors.get(role).map(|(_, color)| *color);
                Some((std::cmp::Reverse(position), name.clone(), color))
            })
            .collect();
        named.sort();
        named
            .into_iter()
            .map(|(_, name, color)| (name, color))
            .collect()
    }

    pub fn role_icon(&self, roles: &[String]) -> Option<Arc<str>> {
        if !self.role_icons_allowed {
            return None;
        }
        roles
            .iter()
            .filter(|role| self.role_icons.contains_key(*role))
            .max_by_key(|role| self.role_positions.get(*role).copied().unwrap_or_default())
            .and_then(|role| self.role_icons.get(role).cloned())
    }

    pub fn group_role_icon(&self, role: &str) -> Option<Arc<str>> {
        self.role_icons_allowed
            .then(|| self.role_icons.get(role).cloned())
            .flatten()
    }

    pub fn color(&self, roles: &[String]) -> Option<u32> {
        roles
            .iter()
            .filter_map(|role| self.role_colors.get(role))
            .max_by_key(|(position, _)| *position)
            .map(|(_, color)| *color)
    }
}

pub fn user_id(ready: &Value) -> Option<&str> {
    ready["user"]["id"].as_str()
}

pub fn auth_token(ready: &Value) -> Option<&str> {
    ready["auth_token"]
        .as_str()
        .filter(|token| !token.is_empty())
}

pub fn servers(ready: &Value) -> Vec<Server> {
    ready["guilds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(server)
        .collect()
}

pub fn server(guild: &Value) -> Option<Server> {
    let id = guild["id"].as_str()?.to_owned();
    let name = guild["name"]
        .as_str()
        .or_else(|| guild["properties"]["name"].as_str())
        .unwrap_or(&id)
        .to_owned();
    let owner_id = guild["owner_id"]
        .as_str()
        .or_else(|| guild["properties"]["owner_id"].as_str())
        .map(str::to_owned);
    let icon = guild["icon"]
        .as_str()
        .or_else(|| guild["properties"]["icon"].as_str())
        .map(|hash| server_icon(&id, hash));
    let banner = guild["banner"]
        .as_str()
        .or_else(|| guild["properties"]["banner"].as_str())
        .map(|hash| self::banner(&id, hash));
    let features = guild["features"]
        .as_array()
        .or_else(|| guild["properties"]["features"].as_array());
    let has = |name: &str| {
        features
            .into_iter()
            .flatten()
            .any(|feature| feature.as_str() == Some(name))
    };
    let premium_tier = guild["premium_tier"]
        .as_u64()
        .or_else(|| guild["properties"]["premium_tier"].as_u64())
        .unwrap_or_default();
    let mut server = Server {
        tag: offered_tag(guild),
        id,
        name,
        icon,
        banner,
        member_count: guild["member_count"].as_u64(),
        owner_id,
        premium_tier: u8::try_from(premium_tier).unwrap_or(u8::MAX),
        age_restricted: matches!(
            guild["nsfw_level"]
                .as_u64()
                .or_else(|| guild["properties"]["nsfw_level"].as_u64()),
            Some(1 | 3)
        ),
        role_icons_allowed: premium_tier >= 2 || has("ROLE_ICONS"),
        activity_feed: if has("ACTIVITY_FEED_ENABLED_BY_USER") {
            Some(true)
        } else if has("ACTIVITY_FEED_DISABLED_BY_USER") {
            Some(false)
        } else {
            None
        },
        mfa_level: guild["mfa_level"]
            .as_u64()
            .or_else(|| guild["properties"]["mfa_level"].as_u64())
            .map_or(0, |level| u8::try_from(level).unwrap_or(1)),
        emojis: Arc::new(emojis(&guild["emojis"])),
        stickers: Arc::new(crate::stickers::parse_all(&guild["stickers"])),
        events: Arc::new(scheduled_events(&guild["guild_scheduled_events"])),
        boosts: guild["premium_subscription_count"]
            .as_u64()
            .or_else(|| guild["properties"]["premium_subscription_count"].as_u64())
            .map_or(0, |count| u32::try_from(count).unwrap_or(u32::MAX)),
        boost_bar: guild["premium_progress_bar_enabled"]
            .as_bool()
            .or_else(|| guild["properties"]["premium_progress_bar_enabled"].as_bool())
            .unwrap_or(false),
        joined_at: guild["joined_at"].as_str().map(str::to_owned),
        default_level: Level::from(&guild["properties"]["default_message_notifications"])
            .or_else(|| Level::from(&guild["default_message_notifications"]))
            .unwrap_or_default(),
        unavailable: guild["unavailable"].as_bool().unwrap_or(false),
        forwarding_disabled: has("FORWARDING_DISABLED"),
        verified: has("VERIFIED") || has("PARTNERED"),
        community: has("COMMUNITY"),
        onboarding: has("GUILD_ONBOARDING"),
        rules_channel: guild["rules_channel_id"]
            .as_str()
            .or_else(|| guild["properties"]["rules_channel_id"].as_str())
            .map(str::to_owned),
        afk_channel: guild["afk_channel_id"]
            .as_str()
            .or_else(|| guild["properties"]["afk_channel_id"].as_str())
            .map(str::to_owned),
        ..Default::default()
    };
    for role in guild["roles"].as_array().into_iter().flatten() {
        server.put_role(role);
    }
    let channels = guild["channels"].as_array().into_iter().flatten();
    for channel in channels {
        if is_thread(channel) {
            server.put_thread(channel);
        } else {
            server.add_channel(channel);
        }
    }
    server.sort_channels();
    let mut threads: Vec<Channel> = guild["threads"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(parse_thread)
        .collect();
    for details in threads
        .iter_mut()
        .filter_map(|thread| thread.thread.as_deref_mut())
    {
        details.joined = true;
    }
    threads.append(&mut server.threads);
    threads.sort_by_cached_key(|thread| std::cmp::Reverse(thread.id.parse::<u64>().unwrap_or(0)));
    threads.dedup_by(|later, earlier| later.id == earlier.id);
    server.threads = threads;
    Some(server)
}

fn permute<T>(list: &mut [T], mut order: Vec<usize>) {
    for at in 0..list.len() {
        let mut from = order[at];
        while from < at {
            from = order[from];
        }
        order[at] = from;
        list.swap(at, from);
    }
}

pub fn is_thread(channel: &Value) -> bool {
    matches!(
        channel["type"].as_u64(),
        Some(ANNOUNCEMENT_THREAD | PUBLIC_THREAD | PRIVATE_THREAD)
    )
}

fn overwrites(channel: &Value) -> Vec<Overwrite> {
    channel["permission_overwrites"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|overwrite| {
            Some(Overwrite {
                id: overwrite["id"].as_str()?.to_owned(),
                member: overwrite["type"].as_u64() == Some(1) || overwrite["type"] == "member",
                allow: bits(&overwrite["allow"]),
                deny: bits(&overwrite["deny"]),
            })
        })
        .collect()
}

pub fn parse_thread(value: &Value) -> Option<Channel> {
    if !is_thread(value) {
        return None;
    }
    let mut thread = parse_channel(value)?;
    let metadata = &value["thread_metadata"];
    let mut details = Thread {
        owner: value["owner_id"].as_str().map(str::to_owned),
        private: value["type"].as_u64() == Some(PRIVATE_THREAD),
        archived: metadata["archived"].as_bool().unwrap_or(false),
        locked: metadata["locked"].as_bool().unwrap_or(false),
        messages: value["message_count"].as_u64().unwrap_or_default(),
        last_message: value["last_message_id"].as_str().map_or(0, snowflake),
        archive_after: metadata["auto_archive_duration"]
            .as_u64()
            .and_then(|minutes| u16::try_from(minutes).ok())
            .unwrap_or_default(),
        archive_changed: metadata["archive_timestamp"]
            .as_str()
            .and_then(crate::message::iso_ms)
            .unwrap_or_default(),
        members: value["member_count"]
            .as_u64()
            .and_then(|count| u32::try_from(count).ok())
            .unwrap_or_default(),
        member_preview: member_preview(&value["member_ids_preview"]).unwrap_or_default(),
        tags: forum::applied_tags(value),
        pinned: forum::pinned(value),
        ..Default::default()
    };
    if value["member"].is_object() {
        details.join(&value["member"]);
    }
    thread.thread = Some(Box::new(details));
    Some(thread)
}

fn parse_channel(channel: &Value) -> Option<Channel> {
    Some(Channel {
        channel_type: channel["type"]
            .as_u64()
            .and_then(|kind| u8::try_from(kind).ok()),
        id: channel["id"].as_str()?.to_owned(),
        name: channel["name"].as_str().unwrap_or_default().to_owned(),
        position: channel["position"].as_i64().unwrap_or_default(),
        parent: channel["parent_id"].as_str().map(str::to_owned),
        topic: channel["topic"]
            .as_str()
            .filter(|topic| !topic.trim().is_empty())
            .map(Arc::from),
        overwrites: Arc::new(overwrites(channel)),
        announcement: channel["type"].as_u64() == Some(GUILD_ANNOUNCEMENT),
        stage: channel["type"].as_u64() == Some(GUILD_STAGE_VOICE),
        media: channel["type"].as_u64() == Some(GUILD_MEDIA),
        nsfw: channel["nsfw"].as_bool().unwrap_or(false),
        archive_after: channel["default_auto_archive_duration"]
            .as_u64()
            .and_then(|minutes| u16::try_from(minutes).ok())
            .unwrap_or_default(),
        forum: forum::parse(channel),
        slowmode: channel["rate_limit_per_user"]
            .as_u64()
            .and_then(|seconds| u32::try_from(seconds).ok())
            .unwrap_or_default(),
        ..Default::default()
    })
}

pub fn display_name(user: &Value) -> Option<&str> {
    user["global_name"]
        .as_str()
        .filter(|name| !name.is_empty())
        .or_else(|| user["username"].as_str())
}

pub(crate) fn cdn() -> &'static str {
    client::test_server().unwrap_or("https://cdn.discordapp.com")
}

pub(crate) fn media() -> &'static str {
    client::test_server().unwrap_or("https://media.discordapp.net")
}

pub const STICKER_LOTTIE: u64 = 3;
pub const STICKER_GIF: u64 = 4;

pub fn sticker(id: &str, format: u64) -> String {
    sticker_at(id, format, crate::stickers::MESSAGE_SIZE)
}

pub fn is_sticker(url: &str) -> bool {
    [cdn(), media()].iter().any(|base| {
        url.strip_prefix(*base)
            .and_then(|path| path.strip_prefix("/stickers/"))
            .is_some()
    })
}

pub fn sticker_at(id: &str, format: u64, size: u32) -> String {
    match format {
        STICKER_GIF => format!("{}/stickers/{id}.gif?size={size}", media()),
        STICKER_LOTTIE => format!("{}/stickers/{id}.json", cdn()),
        _ => format!("{}/stickers/{id}.png?size={size}", cdn()),
    }
}

pub fn lottie_sticker(url: &str) -> bool {
    url.strip_prefix(cdn())
        .and_then(|path| path.strip_prefix("/stickers/"))
        .and_then(|file| file.strip_suffix(".json"))
        .is_some_and(|id| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()))
}

pub fn custom_emoji(id: &str, animated: bool, size: u32) -> String {
    let (format, moving) = if animated {
        ("webp", "&animated=true")
    } else {
        ("png", "")
    };
    format!("{}/emojis/{id}.{format}?size={size}{moving}", cdn())
}

fn offered_tag(guild: &Value) -> Option<crate::message::Tag> {
    let id = guild["id"]
        .as_str()
        .or_else(|| guild["properties"]["id"].as_str())?;
    let guild_id = id.parse().ok()?;
    let profile = match &guild["properties"]["profile"] {
        Value::Null => &guild["profile"],
        profile => profile,
    };
    let text = profile["tag"]
        .as_str()
        .map(str::trim)
        .filter(|tag| !tag.is_empty())?;
    Some(crate::message::Tag {
        text: text.into(),
        badge: profile["badge"]
            .as_str()
            .filter(|badge| !badge.is_empty())
            .map(|badge| guild_tag_badge(id, badge).into()),
        guild: Some(guild_id),
    })
}

pub fn guild_tag_badge(guild: &str, hash: &str) -> String {
    format!("{}/clan-badges/{guild}/{hash}.png?size=32", cdn())
}

pub fn badge_icon(hash: &str) -> String {
    format!("{}/badge-icons/{hash}.png", cdn())
}

pub fn is_asset_svg(url: &str) -> bool {
    url.ends_with(".svg")
        && url
            .strip_prefix(cdn())
            .is_some_and(|path| path.starts_with("/assets/content/"))
}

pub fn server_icon(guild: &str, hash: &str) -> String {
    format!("{}/icons/{guild}/{hash}.webp?size={PICTURE_SIZE}", cdn())
}

pub fn avatar(user: &str, hash: Option<&str>) -> String {
    match hash {
        Some(hash) => format!("{}/avatars/{user}/{hash}.webp?size={PICTURE_SIZE}", cdn()),
        None => default_avatar(user.parse::<u64>().map_or(0, |id| (id >> 22) % 6)),
    }
}

pub fn default_avatar(index: u64) -> String {
    format!("{}/embed/avatars/{index}.png", cdn())
}

pub fn role_icon(role: &str, hash: &str) -> String {
    format!("{}/role-icons/{role}/{hash}.png?size=64", cdn())
}

pub fn banner(user: &str, hash: &str) -> String {
    format!("{}/banners/{user}/{hash}.webp?size=600", cdn())
}

pub fn splash(guild: &str, hash: &str) -> String {
    format!("{}/splashes/{guild}/{hash}.png?size=600", cdn())
}

pub fn application_icon(application: &str, hash: &str) -> String {
    format!(
        "{}/app-icons/{application}/{hash}.png?size={PICTURE_SIZE}",
        cdn()
    )
}

pub fn member_banner(guild: &str, user: &str, hash: &str) -> String {
    format!(
        "{}/guilds/{guild}/users/{user}/banners/{hash}.webp?size=600",
        cdn()
    )
}

pub fn member_avatar(guild: &str, user: &str, hash: &str) -> String {
    format!(
        "{}/guilds/{guild}/users/{user}/avatars/{hash}.webp?size={PICTURE_SIZE}",
        cdn()
    )
}

fn murmur3(data: &[u8]) -> u32 {
    const C1: u32 = 0xcc9e_2d51;
    const C2: u32 = 0x1b87_3593;
    let scramble = |k: u32| k.wrapping_mul(C1).rotate_left(15).wrapping_mul(C2);
    let mut hash = 0u32;
    let mut blocks = data.chunks_exact(4);
    for block in &mut blocks {
        let k = u32::from_le_bytes([block[0], block[1], block[2], block[3]]);
        hash = (hash ^ scramble(k))
            .rotate_left(13)
            .wrapping_mul(5)
            .wrapping_add(0xe654_6b64);
    }
    let tail = blocks.remainder();
    if !tail.is_empty() {
        let k = tail
            .iter()
            .rev()
            .fold(0, |k, &byte| k << 8 | u32::from(byte));
        hash ^= scramble(k);
    }
    hash ^= data.len() as u32;
    hash ^= hash >> 16;
    hash = hash.wrapping_mul(0x85eb_ca6b);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae35);
    hash ^ hash >> 16
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn preserves_exact_channel_types_for_component_filters() {
        for kind in [0, 2, 5, 10, 11, 12, 13, 15, 16] {
            let channel = parse_channel(&serde_json::json!({"id": "1", "type": kind})).unwrap();
            assert_eq!(channel.channel_type, Some(kind as u8));
        }
    }

    #[test]
    fn servers_offer_their_tag_from_their_profile() {
        let guild = json!({"id": "9", "properties": {"profile": {"tag": "GUYS", "badge": "abc"}}});
        let tag = offered_tag(&guild).unwrap();
        assert_eq!(&*tag.text, "GUYS");
        assert!(
            tag.badge
                .unwrap()
                .ends_with("/clan-badges/9/abc.png?size=32")
        );
        assert_eq!(offered_tag(&json!({"id": "9", "profile": null})), None);
    }

    #[test]
    fn only_lottie_sticker_addresses_are_lottie() {
        assert!(lottie_sticker(&sticker("9", STICKER_LOTTIE)));
        for url in [
            sticker("9", 1),
            sticker("9", STICKER_GIF),
            format!("{}/stickers/.json", cdn()),
            format!("{}/stickers/9.json?x=1", cdn()),
            format!("{}/attachments/1/2/9.json", cdn()),
            "https://example.com/stickers/9.json".into(),
        ] {
            assert!(!lottie_sticker(&url), "{url}");
        }
    }

    #[test]
    fn reads_user_ready_guilds() {
        let ready = json!({
            "user": {"id": "1"},
            "guilds": [{
                "id": "10",
                "properties": {"name": "Test", "icon": "abc"},
                "channels": [
                    {"id": "12", "name": "Second", "type": 2, "position": 2},
                    {"id": "11", "name": "general", "type": 0, "position": 0},
                    {"id": "13", "name": "Lounge", "type": 2, "position": 1},
                ],
            }],
        });
        assert_eq!(user_id(&ready), Some("1"));
        let servers = servers(&ready);
        assert_eq!(servers[0].name, "Test");
        assert_eq!(
            servers[0].icon.as_deref(),
            Some("https://cdn.discordapp.com/icons/10/abc.webp?size=128")
        );
        let names: Vec<_> = servers[0]
            .voice_channels
            .iter()
            .map(|c| c.name.as_str())
            .collect();
        assert_eq!(names, ["Lounge", "Second"]);
    }

    #[test]
    fn role_icons_show_only_where_the_server_may_have_them() {
        let guild = |tier: u64, features: &[&str]| {
            json!({
                "id": "10",
                "properties": {"name": "Test", "premium_tier": tier, "features": features},
                "roles": [
                    {"id": "10", "name": "@everyone", "permissions": "0", "position": 0},
                    {"id": "20", "name": "Mods", "permissions": "0", "position": 2, "icon": "abc"},
                ],
            })
        };
        let mine = ["20".to_owned()];
        for (tier, features, shown) in [
            (0, &[][..], false),
            (1, &["BANNER"][..], false),
            (2, &[][..], true),
            (3, &[][..], true),
            (0, &["ROLE_ICONS"][..], true),
        ] {
            let server = server(&guild(tier, features)).unwrap();
            assert_eq!(server.role_icon(&mine).is_some(), shown, "tier {tier}");
            assert_eq!(server.group_role_icon("20").is_some(), shown, "tier {tier}");
        }
        let server = server(&guild(2, &[])).unwrap();
        assert!(
            server
                .role_icon(&mine)
                .unwrap()
                .contains("/role-icons/20/abc.png")
        );
    }

    #[test]
    fn channels_say_what_their_icons_mark() {
        let guild = json!({
            "id": "10",
            "properties": {"name": "Test", "rules_channel_id": "11", "afk_channel_id": "15"},
            "roles": [{"id": "10", "name": "@everyone", "permissions": (VIEW_CHANNEL | CONNECT).to_string(), "position": 0}],
            "channels": [
                {"id": "11", "name": "rules", "type": 0, "position": 0},
                {"id": "12", "name": "news", "type": 5, "position": 1, "nsfw": true},
                {"id": "13", "name": "art", "type": 16, "position": 2},
                {"id": "14", "name": "staff", "type": 0, "position": 3,
                 "permission_overwrites": [{"id": "10", "type": 0, "allow": "0", "deny": VIEW_CHANNEL.to_string()}]},
                {"id": "15", "name": "Lounge", "type": 2, "position": 0,
                 "permission_overwrites": [{"id": "10", "type": 0, "allow": "0", "deny": CONNECT.to_string()}]},
                {"id": "16", "name": "Talks", "type": 13, "position": 1},
            ],
        });
        let server = server(&guild).unwrap();
        assert_eq!(server.rules_channel.as_deref(), Some("11"));
        assert_eq!(server.afk_channel.as_deref(), Some("15"));
        let channel = |id: &str| server.channel(id).unwrap();
        assert!(channel("12").announcement && channel("12").nsfw);
        assert!(channel("13").media && !channel("13").nsfw);
        assert!(channel("16").stage);
        let private: Vec<_> = ["11", "12", "13", "14", "15", "16"]
            .into_iter()
            .filter(|id| server.private(channel(id)))
            .collect();
        assert_eq!(
            private,
            ["14", "15"],
            "@everyone may not see staff, nor connect to Lounge"
        );
    }

    #[test]
    fn channels_with_the_same_readers_share_a_list() {
        let overwrite = |id: &str, allow: u64, deny: u64| Overwrite {
            id: id.into(),
            member: false,
            allow,
            deny,
        };
        let channel = |id: &str, overwrites: Vec<Overwrite>| Channel {
            id: id.into(),
            overwrites: overwrites.into(),
            ..Default::default()
        };
        let mut server = Server {
            id: "10".into(),
            roles: HashMap::from([("10".into(), VIEW_CHANNEL)]).into(),
            text_channels: vec![
                channel("1", vec![]),
                channel("2", vec![overwrite("10", 0, SEND_MESSAGES)]),
                channel("5", vec![overwrite("30", VIEW_CHANNEL, 0)]),
                channel("6", vec![overwrite("10", 0, VIEW_CHANNEL)]),
                channel(
                    "3",
                    vec![
                        overwrite("10", 0, VIEW_CHANNEL),
                        overwrite("30", VIEW_CHANNEL, 0),
                    ],
                ),
                channel(
                    "4",
                    vec![
                        overwrite("30", VIEW_CHANNEL, 0),
                        overwrite("10", 0, VIEW_CHANNEL),
                    ],
                ),
            ],
            ..Default::default()
        };
        assert_eq!(server.readers("1"), "everyone");
        assert_eq!(server.readers("2"), "everyone");
        assert_eq!(server.readers("5"), "everyone");
        assert_eq!(server.readers("3"), "3643570923");
        assert_eq!(server.readers("3"), server.readers("4"));
        assert_eq!(server.readers("6"), "3007946959");
        assert_ne!(
            server.readers("9"),
            server.readers("1"),
            "unknown channels share nothing"
        );
        server.roles = HashMap::from([("10".into(), 0)]).into();
        assert_eq!(server.readers("5"), murmur3(b"allow:30").to_string());
    }

    #[test]
    fn hashes_as_discords_client_does() {
        for (text, hash) in [
            ("", 0),
            ("a", 1_009_084_850),
            ("ab", 2_613_040_991),
            ("abc", 3_017_643_002),
            ("hello", 613_153_351),
        ] {
            assert_eq!(murmur3(text.as_bytes()), hash, "{text:?}");
        }
    }

    #[test]
    fn a_server_counts_its_events_that_have_not_ended() {
        let event = |id: &str, start: &str, status: u64| {
            json!({"id": id, "name": id, "scheduled_start_time": start, "status": status,
                "entity_metadata": {"location": "Here"}, "user_count": 3})
        };
        let mut server = Server {
            events: Arc::new(scheduled_events(&json!([
                event("b", "2026-11-02T10:00:00+00:00", 1),
                event("a", "2026-11-01T10:00:00+00:00", 2),
                event("done", "2026-10-01T10:00:00+00:00", 3),
                event("off", "2026-10-02T10:00:00+00:00", 4),
            ]))),
            ..Default::default()
        };
        let ids = |server: &Server| {
            server
                .events
                .iter()
                .map(|e| e.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&server), ["a", "b"], "soonest first, only live ones");
        assert_eq!(server.events[0].location.as_deref(), Some("Here"));
        assert_eq!(server.events[0].interested, 3);
        let new = ScheduledEvent::parse(&event("c", "2026-11-01T12:00:00+00:00", 1)).unwrap();
        server.put_event(new, false);
        assert_eq!(ids(&server), ["a", "c", "b"]);
        let gone = ScheduledEvent::parse(&event("a", "2026-11-01T10:00:00+00:00", 2)).unwrap();
        server.put_event(gone, true);
        assert_eq!(ids(&server), ["c", "b"]);
        let ended = ScheduledEvent::parse(&event("c", "2026-11-01T12:00:00+00:00", 3)).unwrap();
        server.put_event(ended, false);
        assert_eq!(ids(&server), ["b"], "one that ended no longer counts");
    }

    #[test]
    fn channel_permissions_follow_roles_and_overwrites() {
        let everyone = VIEW_CHANNEL | CONNECT;
        let server = Server {
            id: "10".into(),
            owner_id: Some("99".into()),
            roles: HashMap::from([
                ("10".into(), everyone),
                ("20".into(), 0),
                ("30".into(), ADMINISTRATOR),
            ])
            .into(),
            ..Default::default()
        };
        let open = Channel::default();
        let staff = Channel {
            overwrites: vec![
                Overwrite {
                    id: "10".into(),
                    member: false,
                    allow: 0,
                    deny: VIEW_CHANNEL,
                },
                Overwrite {
                    id: "20".into(),
                    member: false,
                    allow: VIEW_CHANNEL,
                    deny: 0,
                },
            ]
            .into(),
            ..Default::default()
        };
        let banned = Channel {
            overwrites: vec![Overwrite {
                id: "1".into(),
                member: true,
                allow: 0,
                deny: CONNECT,
            }]
            .into(),
            ..Default::default()
        };
        assert_eq!(server.access(&open, "1", &[]), Access::Join);
        assert_eq!(server.access(&staff, "1", &[]), Access::Hidden);
        assert_eq!(server.access(&staff, "1", &["20".into()]), Access::Join);
        assert_eq!(server.access(&banned, "1", &[]), Access::Locked);
        assert_eq!(server.access(&banned, "2", &[]), Access::Join);
        assert_eq!(
            server.access(&staff, "99", &[]),
            Access::Join,
            "the owner sees everything"
        );
        assert_eq!(
            server.access(&staff, "1", &["30".into()]),
            Access::Join,
            "administrators too"
        );
    }

    #[test]
    fn slowmode_and_forwarding_follow_permissions_and_features() {
        use permission::{MANAGE_MESSAGES, READ_MESSAGE_HISTORY};
        let mut server = server(&json!({
            "id": "10", "properties": {"name": "Test", "features": ["FORWARDING_DISABLED"]},
        }))
        .unwrap();
        assert!(server.forwarding_disabled);
        server.forwarding_disabled = false;
        server.roles = HashMap::from([
            ("10".into(), VIEW_CHANNEL | READ_MESSAGE_HISTORY),
            ("20".into(), MANAGE_MESSAGES),
        ])
        .into();
        let slow =
            parse_channel(&json!({"id": "11", "type": 0, "rate_limit_per_user": 30})).unwrap();
        assert_eq!(slow.slowmode, 30);
        assert!(server.slowed(&slow, "1", &[]));
        assert!(
            !server.slowed(&slow, "1", &["20".into()]),
            "moderators bypass it"
        );
        assert!(server.forwards_from(&slow, "1", &[]));
        let unread = Channel {
            overwrites: vec![Overwrite {
                id: "10".into(),
                member: false,
                allow: 0,
                deny: READ_MESSAGE_HISTORY,
            }]
            .into(),
            ..Default::default()
        };
        assert!(!server.forwards_from(&unread, "1", &[]));
    }

    #[test]
    fn a_timeout_leaves_its_member_viewing_and_reading() {
        use permission::{MANAGE_MESSAGES, READ_MESSAGE_HISTORY, SEND_MESSAGES};
        let mut server = Server {
            id: "10".into(),
            owner_id: Some("99".into()),
            roles: HashMap::from([
                (
                    "10".into(),
                    VIEW_CHANNEL | READ_MESSAGE_HISTORY | SEND_MESSAGES,
                ),
                ("20".into(), MANAGE_MESSAGES | permission::KICK_MEMBERS),
                ("30".into(), ADMINISTRATOR),
            ])
            .into(),
            my_timeout: Some(Timeout {
                user: "1".into(),
                until: u64::MAX,
            }),
            ..Default::default()
        };
        let general = Channel {
            overwrites: vec![Overwrite {
                id: "1".into(),
                member: true,
                allow: SEND_MESSAGES,
                deny: 0,
            }]
            .into(),
            ..Default::default()
        };
        let mods = ["20".to_owned()];
        assert_eq!(
            server.channel_permissions(&general, "1", &mods),
            VIEW_CHANNEL | READ_MESSAGE_HISTORY
        );
        assert_eq!(
            server.server_permissions("1", &mods),
            VIEW_CHANNEL | READ_MESSAGE_HISTORY
        );
        assert!(!server.may_send(&general, "1", &mods));
        assert_eq!(server.deletes(&general, "1", &mods), Deletes::Own);
        assert!(
            server.may_send(&general, "2", &mods),
            "only the one timed out"
        );
        assert_eq!(
            server.server_permissions("1", &["30".into()]),
            permission::ALL,
            "nor administrators"
        );
        server.my_timeout.as_mut().unwrap().user = "99".into();
        assert!(server.may_send(&general, "99", &[]), "nor the owner");
    }

    #[test]
    fn deletes_follow_manage_messages_and_archived_threads() {
        use permission::{MANAGE_MESSAGES, SEND_MESSAGES};
        let mut server = Server {
            id: "10".into(),
            ..Default::default()
        };
        let general = Channel::default();
        assert_eq!(
            server.deletes(&general, "1", &["20".into()]),
            Deletes::Own,
            "without the roles"
        );
        server.roles = HashMap::from([
            (
                "10".into(),
                VIEW_CHANNEL | SEND_MESSAGES | SEND_MESSAGES_IN_THREADS,
            ),
            ("20".into(), MANAGE_MESSAGES),
        ])
        .into();
        assert_eq!(server.deletes(&general, "1", &[]), Deletes::Own);
        assert_eq!(server.deletes(&general, "1", &["20".into()]), Deletes::Any);
        let thread = |archived, locked| Channel {
            thread: Some(Box::new(Thread {
                archived,
                locked,
                ..Default::default()
            })),
            ..Default::default()
        };
        assert_eq!(
            server.deletes(&thread(false, true), "1", &["20".into()]),
            Deletes::Any,
            "an open thread, even locked"
        );
        assert_eq!(server.deletes(&thread(true, false), "1", &[]), Deletes::Own);
        assert_eq!(
            server.deletes(&thread(true, true), "1", &["20".into()]),
            Deletes::None
        );
        let quiet = Channel {
            overwrites: vec![Overwrite {
                id: "10".into(),
                member: false,
                allow: 0,
                deny: SEND_MESSAGES_IN_THREADS,
            }]
            .into(),
            ..thread(true, false)
        };
        assert_eq!(
            server.deletes(&quiet, "1", &["20".into()]),
            Deletes::None,
            "one it may not open again"
        );
        let message = |author: &str, invoker: Option<&str>| crate::message::Message {
            author_id: author.into(),
            invoker: invoker.map(str::to_owned),
            ..Default::default()
        };
        assert!(Deletes::Own.allow(&message("1", None), "1"));
        assert!(!Deletes::Own.allow(&message("2", None), "1"));
        assert!(
            Deletes::Own.allow(&message("2", Some("1")), "1"),
            "an app's answer to its command"
        );
        assert!(!Deletes::Own.allow(&message("2", Some("3")), "1"));
        assert!(Deletes::Any.allow(&message("2", None), "1"));
        assert!(!Deletes::None.allow(&message("1", None), "1"));
        let call = crate::message::Message {
            undeletable: true,
            ..message("1", None)
        };
        assert!(!Deletes::Any.allow(&call, "1"));
    }

    #[test]
    fn placing_channels_moves_them_and_says_where_they_were() {
        let mut server = server(&json!({
            "id": "10",
            "channels": [
                {"id": "4", "type": 4, "name": "Talk", "position": 0},
                {"id": "5", "type": 4, "name": "Games", "position": 1},
                {"id": "11", "type": 0, "name": "general", "position": 0, "parent_id": "4"},
                {"id": "12", "type": 0, "name": "news", "position": 1, "parent_id": "4"},
            ],
        }))
        .unwrap();
        let placement = |id: &str, position, parent: Option<Option<&str>>| Placement {
            id: id.into(),
            position,
            parent: parent.map(|parent| parent.map(str::to_owned)),
        };
        let was = server.place(&[
            placement("12", 0, Some(Some("5"))),
            placement("11", 1, None),
            placement("5", 0, None),
            placement("4", 1, None),
        ]);
        assert_eq!(
            was,
            [
                placement("12", 1, Some(Some("4"))),
                placement("11", 0, None),
                placement("5", 1, None),
                placement("4", 0, None),
            ]
        );
        let order: Vec<_> = server
            .text_channels
            .iter()
            .map(|channel| (channel.id.as_str(), channel.parent.as_deref()))
            .collect();
        assert_eq!(
            order,
            [("12", Some("5")), ("11", Some("4"))],
            "Games comes first"
        );
        server.place(&was);
        assert_eq!(server.text_channels[0].id, "11");
    }

    #[test]
    fn categories_keep_their_overwrites() {
        let mut server = server(&json!({
            "id": "10",
            "roles": [{"id": "10", "permissions": VIEW_CHANNEL.to_string()},
                      {"id": "20", "permissions": "0"}],
            "channels": [{"id": "4", "type": 4, "name": "Staff", "position": 0,
                          "permission_overwrites": [
                              {"id": "10", "type": 0, "allow": "0", "deny": VIEW_CHANNEL.to_string()},
                              {"id": "20", "type": 0, "allow": VIEW_CHANNEL.to_string(), "deny": "0"},
                          ]}],
        }))
        .unwrap();
        let sees = |server: &Server, roles: &[String]| {
            server
                .category_permissions("4", "1", roles)
                .map(|held| held & VIEW_CHANNEL != 0)
        };
        assert_eq!(sees(&server, &[]), Some(false));
        assert_eq!(sees(&server, &["20".into()]), Some(true));
        assert_eq!(server.category_permissions("5", "1", &[]), None);
        server.put_channel(&json!({"id": "4", "type": 4, "name": "Staff", "position": 0}));
        assert_eq!(sees(&server, &[]), Some(true));
    }

    #[test]
    fn server_permissions_and_the_role_hierarchy() {
        use permission::*;
        let mut server = server(&json!({
            "id": "10", "owner_id": "99",
            "properties": {"name": "Test", "default_message_notifications": 0},
            "roles": [
                {"id": "10", "name": "@everyone", "permissions": "1024", "position": 0},
                {"id": "20", "name": "Mods", "permissions": (KICK_MEMBERS | MANAGE_ROLES).to_string(), "position": 3},
                {"id": "30", "name": "Helpers", "permissions": "0", "position": 2},
                {"id": "40", "name": "Admins", "permissions": ADMINISTRATOR.to_string(), "position": 5},
                {"id": "50", "name": "Bot", "permissions": "0", "position": 1, "managed": true},
            ],
        }))
        .unwrap();
        assert_eq!(server.default_level, Level::All);
        let mods = ["20".to_owned()];
        let helpers = ["30".to_owned()];
        let admins = ["40".to_owned()];
        let may = |user: &str, roles: &[String], bit: u64| {
            server.server_permissions(user, roles) & bit != 0
        };
        assert!(may("1", &mods, KICK_MEMBERS));
        assert!(!may("1", &mods, BAN_MEMBERS));
        assert!(!may("1", &[], KICK_MEMBERS));
        assert!(may("1", &[], VIEW_CHANNEL), "from @everyone");
        assert!(
            may("1", &admins, MODERATE_MEMBERS),
            "administrators may all"
        );
        assert!(may("99", &[], MANAGE_GUILD), "so may the owner");

        assert!(server.outranks("1", &mods, "2", &helpers));
        assert!(!server.outranks("2", &helpers, "1", &mods));
        assert!(!server.outranks("1", &mods, "3", &mods), "an equal");
        assert!(!server.outranks("1", &admins, "99", &[]));
        assert!(server.outranks("99", &[], "1", &admins));
        assert!(!server.outranks("1", &admins, "1", &admins));

        assert!(server.may_grant("1", &mods, "30"));
        assert!(!server.may_grant("1", &mods, "20"), "not their own level");
        assert!(!server.may_grant("1", &mods, "40"));
        assert!(!server.may_grant("1", &mods, "50"), "managed");
        assert!(!server.may_grant("1", &mods, "10"), "@everyone");
        assert!(!server.may_grant("2", &helpers, "50"));
        assert!(!server.may_grant("2", &helpers, "10"));
        assert!(!server.may_grant("2", &["30".to_owned()], "10"));
        assert!(server.may_grant("99", &[], "40"), "the owner grants any");
        assert!(!server.may_grant("99", &[], "77"), "not one it lacks");
        assert!(server.may_grant("1", &admins, "20"));

        server.remove_role("50");
        assert!(server.managed_roles.is_empty());
    }

    #[test]
    fn falls_back_to_default_avatars() {
        assert_eq!(
            avatar("1", Some("abc")),
            "https://cdn.discordapp.com/avatars/1/abc.webp?size=128"
        );
        assert_eq!(
            avatar("1400000000000000200", None),
            "https://cdn.discordapp.com/embed/avatars/2.png"
        );
    }

    #[test]
    fn prefers_display_names() {
        assert_eq!(
            display_name(&json!({"username": "ann", "global_name": "Ann"})),
            Some("Ann")
        );
        assert_eq!(
            display_name(&json!({"username": "ann", "global_name": null})),
            Some("ann")
        );
    }

    #[test]
    fn a_thread_goes_quiet_its_archive_duration_after_its_last_activity() {
        let at = |ms: u64| crate::message::snowflake_at(ms).to_string();
        let day = 86_400_000;
        let start = 1_760_000_000_000;
        let thread = parse_thread(&json!({
            "id": at(start), "type": 11, "name": "Plans", "parent_id": "11",
            "thread_metadata": {"archived": false, "auto_archive_duration": 1440,
                "archive_timestamp": "2025-10-09T08:53:20+00:00"},
        }))
        .unwrap();
        let details = thread.thread.as_deref().unwrap();
        assert_eq!(
            (details.archive_after, details.archive_changed),
            (1440, start)
        );
        assert_eq!(details.quiet_at(&thread.id), start + day);
        let mut later = details.clone();
        later.last_message = at(start + 2 * day).parse().unwrap();
        assert_eq!(later.quiet_at(&thread.id), start + 3 * day);
        later.archive_changed = start + 4 * day;
        assert_eq!(later.quiet_at(&thread.id), start + 5 * day);
        later.archive_after = 0;
        assert_eq!(later.quiet_at(&thread.id), u64::MAX);
    }

    #[test]
    fn a_group_dm_knows_who_made_it_and_a_dm_has_no_maker() {
        let group = private_channel(&json!({
            "id": "5", "type": 3, "owner_id": "2", "recipient_ids": ["2", "3"],
        }))
        .unwrap();
        assert_eq!(group.owner.as_deref(), Some("2"));
        let dm = private_channel(&json!({
            "id": "6", "type": 1, "owner_id": "2", "recipient_ids": ["2"],
        }))
        .unwrap();
        assert_eq!(dm.owner, None);
    }
}
