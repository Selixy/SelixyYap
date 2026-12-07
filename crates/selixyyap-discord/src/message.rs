use std::{
    collections::{HashMap, HashSet},
    num::NonZeroU64,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};

use serde_json::Value;

use crate::{
    collectibles::{self, Nameplate, Plate, Style},
    components::{self, Card},
    embed::{self, Embed},
    marked::ServerMarks,
    ready::{self, Server},
};

pub(crate) const DISCORD_EPOCH_MS: u64 = 1_420_070_400_000;

const DEFAULT: u64 = 0;
const CALL: u64 = 3;
const PINNED: u64 = 6;
const MEMBER_JOIN: u64 = 7;
const THREAD_CREATED: u64 = 18;
const REPLY: u64 = 19;
const CHAT_INPUT_COMMAND: u64 = 20;
const THREAD_STARTER_MESSAGE: u64 = 21;
const CONTEXT_MENU_COMMAND: u64 = 23;
const POLL_RESULT: u64 = 46;

const FORWARD: u64 = 1;

const USER_INSTALL: &str = "1";

const SUPPRESS_EMBEDS: u64 = 1 << 2;
pub const EPHEMERAL: u64 = 1 << 6;
pub const LOADING: u64 = 1 << 7;
const IS_VOICE_MESSAGE: u64 = 1 << 13;
const WAVEFORM_POINTS: usize = 256;
const FORWARDABLE_FLAGS: u64 = 1 << 0
    | 1 << 1
    | SUPPRESS_EMBEDS
    | 1 << 4
    | 1 << 5
    | 1 << 8
    | 1 << 9
    | 1 << 10
    | 1 << 12
    | IS_VOICE_MESSAGE
    | 1 << 14
    | 1 << 15
    | 1 << 19
    | 1 << 20;

const STICKER_PNG: u64 = 1;
use crate::stickers::MESSAGE_SIZE as STICKER_SIZE;

pub(crate) const IS_SPOILER: u64 = 1 << 3;
const IS_ANIMATED: u64 = 1 << 5;

pub(crate) fn animated(media: &Value) -> bool {
    media["flags"].as_u64().unwrap_or_default() & IS_ANIMATED != 0
        || media["content_type"].as_str() == Some("image/gif")
}

#[derive(Debug)]
pub struct Page {
    pub messages: Vec<Message>,
    pub oldest: Option<u64>,
    pub full: bool,
    pub newest: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Message {
    pub id: String,
    pub channel_id: String,
    #[serde(default)]
    pub application_id: Option<String>,
    #[serde(default)]
    pub flags: u64,
    pub nonce: Option<String>,
    pub author_id: String,
    pub author: String,
    #[serde(default)]
    pub bot: bool,
    #[serde(default)]
    pub verified_app: bool,
    pub content: String,
    pub system: Option<String>,
    #[serde(default, deserialize_with = "crate::cache::saved_notice")]
    pub notice: Option<Notice>,
    pub edited: bool,
    pub reply: Option<Reply>,
    pub attachments: Vec<Attachment>,
    pub embeds: Vec<Embed>,
    #[serde(default)]
    pub components: Vec<Card>,
    pub reactions: Vec<Reaction>,
    pub editable: bool,
    #[serde(default)]
    pub mentions: Vec<String>,
    #[serde(default)]
    pub mention_roles: Vec<String>,
    #[serde(default)]
    pub mention_everyone: bool,
    #[serde(default)]
    pub thread: Option<ThreadLink>,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub forwarded: bool,
    #[serde(default)]
    pub forwardable: bool,
    #[serde(default)]
    pub undeletable: bool,
    #[serde(default)]
    pub invoker: Option<String>,
    #[serde(default)]
    pub interaction: Option<Interaction>,
    #[serde(default)]
    pub poll: Option<Poll>,
    #[serde(default)]
    pub ephemeral: bool,
    #[serde(default)]
    pub loading: bool,
    #[serde(default)]
    pub voice: Option<VoiceMessage>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Interaction {
    pub id: String,
    pub user_id: String,
    pub user: String,
    pub name: Option<String>,
    pub command_type: Option<u64>,
    pub target_user: Option<(String, String)>,
    pub target_message_id: Option<String>,
    pub interacted_message_id: Option<String>,
}

pub const CHAT_INPUT: u64 = 1;
pub const USER_COMMAND: u64 = 2;
pub const MESSAGE_COMMAND: u64 = 3;

const COMPONENT_INTERACTION: u64 = 3;
const MODAL_SUBMIT: u64 = 5;

impl Interaction {
    fn of(value: &Value) -> Option<Self> {
        let metadata = match &value["interaction_metadata"] {
            Value::Object(_) => &value["interaction_metadata"],
            _ => &value["interaction"],
        };
        let used = match metadata["triggering_interaction_metadata"] {
            Value::Object(_) if metadata["type"].as_u64() == Some(MODAL_SUBMIT) => {
                &metadata["triggering_interaction_metadata"]
            }
            _ => metadata,
        };
        let user = &metadata["user"];
        let id = |value: &Value| value.as_str().map(str::to_owned);
        Some(Self {
            id: metadata["id"].as_str()?.to_owned(),
            user_id: id(&user["id"]).unwrap_or_default(),
            user: ready::display_name(user)
                .unwrap_or("Discord user")
                .to_owned(),
            name: (used["type"].as_u64() != Some(COMPONENT_INTERACTION))
                .then(|| id(&used["name"]))
                .flatten()
                .filter(|name| !name.is_empty()),
            command_type: used["command_type"].as_u64(),
            target_user: id(&used["target_user"]["id"]).map(|target| {
                let name = ready::display_name(&used["target_user"]).unwrap_or("Discord user");
                (target, name.to_owned())
            }),
            target_message_id: id(&used["target_message_id"]),
            interacted_message_id: id(&used["interacted_message_id"]),
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct VoiceMessage {
    pub duration_ms: u64,
    pub waveform: Arc<[u8]>,
}

impl VoiceMessage {
    fn of(message: &Value) -> Option<Self> {
        use base64::Engine;
        if message["flags"].as_u64().unwrap_or_default() & IS_VOICE_MESSAGE == 0 {
            return None;
        }
        let recording = &message["attachments"][0];
        let seconds = recording["duration_secs"].as_f64().unwrap_or_default();
        let mut waveform = recording["waveform"]
            .as_str()
            .and_then(|waveform| {
                base64::engine::general_purpose::STANDARD
                    .decode(waveform)
                    .ok()
            })
            .unwrap_or_default();
        waveform.truncate(WAVEFORM_POINTS);
        Some(Self {
            duration_ms: (seconds.max(0.0) * 1000.0).round() as u64,
            waveform: waveform.into(),
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Poll {
    pub question: String,
    pub answers: Vec<PollAnswer>,
    pub expiry: Option<u64>,
    pub multiselect: bool,
    pub counted: bool,
    pub finalized: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PollAnswer {
    pub id: u64,
    pub text: String,
    pub emoji: Option<(String, Option<String>)>,
    pub votes: usize,
    pub me: bool,
}

impl Poll {
    fn of(poll: &Value) -> Option<Self> {
        let counts = poll["results"]["answer_counts"].as_array();
        let answers = poll["answers"]
            .as_array()?
            .iter()
            .filter_map(|answer| {
                let id = answer["answer_id"].as_u64()?;
                let media = &answer["poll_media"];
                let count = counts
                    .into_iter()
                    .flatten()
                    .find(|count| count["id"].as_u64() == Some(id));
                let emoji = &media["emoji"];
                Some(PollAnswer {
                    id,
                    text: media["text"].as_str().unwrap_or_default().to_owned(),
                    emoji: poll_emoji(emoji["id"].as_str(), emoji["name"].as_str()),
                    votes: count.and_then(|count| count["count"].as_u64()).unwrap_or(0) as usize,
                    me: count.and_then(|count| count["me_voted"].as_bool()) == Some(true),
                })
            })
            .collect();
        Some(Self {
            question: poll["question"]["text"].as_str()?.to_owned(),
            answers,
            expiry: poll["expiry"].as_str().and_then(iso_ms),
            multiselect: poll["allow_multiselect"].as_bool().unwrap_or(false),
            counted: poll["results"].is_object(),
            finalized: poll["results"]["is_finalized"].as_bool().unwrap_or(false),
        })
    }

    pub fn closed(&self, now: u64) -> bool {
        self.finalized || self.expiry.is_some_and(|expiry| expiry <= now)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ThreadLink {
    pub id: String,
    pub name: String,
    pub messages: u64,
    pub archived: bool,
}

impl ThreadLink {
    fn of(thread: &Value) -> Option<Self> {
        Some(Self {
            id: thread["id"].as_str()?.to_owned(),
            name: thread["name"].as_str().unwrap_or_default().to_owned(),
            messages: thread["message_count"].as_u64().unwrap_or_default(),
            archived: thread["thread_metadata"]["archived"]
                .as_bool()
                .unwrap_or(false),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Reply {
    Message {
        id: String,
        author_id: String,
        author: String,
        content: String,
    },
    Deleted,
    Unknown {
        id: String,
    },
}

impl Reply {
    pub fn of(original: &Value) -> Self {
        Self::Message {
            id: original["id"].as_str().unwrap_or_default().into(),
            author_id: original["author"]["id"].as_str().unwrap_or_default().into(),
            author: author_name(original).into(),
            content: original["content"].as_str().unwrap_or_default().into(),
        }
    }

    pub fn quoting(original: &Message) -> Self {
        Self::Message {
            id: original.id.clone(),
            author_id: original.author_id.clone(),
            author: original.author.clone(),
            content: original.content.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Attachment {
    #[serde(default)]
    pub id: Option<Arc<str>>,
    pub name: String,
    pub size: Option<u64>,
    pub url: Arc<str>,
    pub image: bool,
    pub dimensions: Option<(u32, u32)>,
    pub preview_url: Option<String>,
    pub view_url: Option<String>,
    #[serde(default)]
    pub still_url: Option<String>,
    #[serde(default)]
    pub video_url: Option<String>,
    #[serde(default, alias = "page_url")]
    pub link_url: Option<Arc<str>>,
    #[serde(default)]
    pub animated: bool,
    pub shown: Shown,
    pub spoiler: bool,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Shown {
    #[default]
    Message,
    Embed(usize),
    Thumbnail(usize),
    Poster(usize),
    Sticker,
    Component(usize),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Reaction {
    pub key: String,
    pub emoji: String,
    pub count: usize,
    pub me: bool,
}

impl Message {
    pub fn mentions_me(&self, me: &str, marks: Option<&ServerMarks>) -> bool {
        self.names_me(me, marks) || self.replies_to(me)
    }

    pub fn names_me(&self, me: &str, marks: Option<&ServerMarks>) -> bool {
        if self.author_id == me {
            return false;
        }
        let named = self.mentions.iter().any(|user| user == me);
        let everyone = self.mention_everyone && marks.is_some_and(|marks| !marks.suppress_everyone);
        let role = marks.is_some_and(|marks| {
            !marks.suppress_roles
                && self
                    .mention_roles
                    .iter()
                    .any(|role| marks.roles.contains(role))
        });
        named || everyone || role
    }

    pub fn replies_to(&self, me: &str) -> bool {
        self.author_id != me
            && matches!(&self.reply, Some(Reply::Message { author_id, .. }) if author_id == me)
    }

    pub fn timestamp(&self) -> u64 {
        snowflake_ms(&self.id) / 1000
    }

    pub fn order(&self) -> u64 {
        self.id.parse().unwrap_or_default()
    }

    pub fn reaction_forms(&self, key: &str) -> (String, String, bool) {
        match self
            .reactions
            .iter()
            .find(|reaction| reaction.key == key || reaction.emoji == key)
        {
            Some(reaction) => (reaction.key.clone(), reaction.emoji.clone(), !reaction.me),
            None => {
                let (shown, api) = picked_emoji(key);
                (shown, api, true)
            }
        }
    }

    pub fn react(&mut self, key: &str, emoji: &str, me: bool, added: bool) {
        match self
            .reactions
            .iter()
            .position(|reaction| reaction.key == key)
        {
            Some(index) => {
                let reaction = &mut self.reactions[index];
                if me && reaction.me == added {
                    return;
                }
                if added {
                    reaction.count += 1;
                    reaction.me |= me;
                } else {
                    reaction.count = reaction.count.saturating_sub(1);
                    reaction.me &= !me;
                    if reaction.count == 0 {
                        self.reactions.remove(index);
                    }
                }
            }
            None if added => self.reactions.push(Reaction {
                key: key.to_owned(),
                emoji: emoji.to_owned(),
                count: 1,
                me,
            }),
            None => {}
        }
    }

    pub fn vote(&mut self, answer: u64, me: bool, added: bool) {
        let Some(answer) = self
            .poll
            .as_mut()
            .and_then(|poll| poll.answers.iter_mut().find(|known| known.id == answer))
        else {
            return;
        };
        if me && answer.me == added {
            return;
        }
        if added {
            answer.votes += 1;
            answer.me |= me;
        } else {
            answer.votes = answer.votes.saturating_sub(1);
            answer.me &= !me;
        }
    }
}

pub fn snowflake_ms(id: &str) -> u64 {
    id.parse::<u64>()
        .map_or(0, |id| (id >> 22) + DISCORD_EPOCH_MS)
}

pub fn snowflake_at(ms: u64) -> u64 {
    ms.saturating_sub(DISCORD_EPOCH_MS) << 22
}

pub fn iso_ms(text: &str) -> Option<u64> {
    let number = |range: std::ops::Range<usize>| text.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    let rest = text.get(19..)?;
    let (fraction, zone) = match rest.strip_prefix('.') {
        Some(rest) => {
            let digits = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            let millis = format!("{:0<3}", &rest[..digits.min(3)]);
            (millis.parse::<i64>().ok()?, &rest[digits..])
        }
        None => (0, rest),
    };
    let offset = match zone {
        "" | "Z" => 0,
        zone => {
            let sign = if zone.starts_with('-') { -1 } else { 1 };
            let hours: i64 = zone.get(1..3)?.parse().ok()?;
            let minutes: i64 = zone.get(4..6)?.parse().ok()?;
            sign * (hours * 60 + minutes) * 60
        }
    };
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second - offset;
    u64::try_from(seconds * 1000 + fraction).ok()
}

pub fn nonce() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    ((now.saturating_sub(DISCORD_EPOCH_MS)) << 22).to_string()
}

fn lasted(ms: u64) -> String {
    let minutes = (ms + 30_000) / 60_000;
    match minutes {
        0 => "a few seconds".into(),
        1 => "a minute".into(),
        2..45 => format!("{minutes} minutes"),
        45..90 => "an hour".into(),
        _ => format!("{} hours", (minutes + 30) / 60),
    }
}

pub(crate) fn written(kind: u64) -> bool {
    matches!(
        kind,
        DEFAULT | REPLY | CHAT_INPUT_COMMAND | CONTEXT_MENU_COMMAND
    )
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Notice {
    Pinned(Option<String>),
    Joined,
    ThreadStarted,
    Call,
    PollResult(PollOutcome),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PollOutcome {
    pub question: String,
    pub message: Option<String>,
    pub winner: Option<(String, u64)>,
    #[serde(default)]
    pub emoji: Option<(String, Option<String>)>,
    #[serde(default)]
    pub tie: Option<u64>,
    #[serde(default)]
    pub unvoted: bool,
}

pub fn parse(value: &Value) -> Option<Message> {
    let kind = value["type"].as_u64().unwrap_or(DEFAULT);
    if kind == THREAD_STARTER_MESSAGE {
        let original = &value["referenced_message"];
        if !original.is_object() {
            return None;
        }
        let mut message = parse(original)?;
        message.id = value["id"].as_str()?.into();
        message.channel_id = value["channel_id"].as_str().unwrap_or_default().into();
        message.nonce = None;
        message.editable = false;
        message.forwardable = false;
        message.undeletable = true;
        message.invoker = None;
        message.thread = None;
        return Some(message);
    }
    let system = match kind {
        kind if written(kind) => None,
        THREAD_CREATED => Some(format!(
            "started a thread: {}.",
            value["content"].as_str().unwrap_or_default()
        )),
        MEMBER_JOIN => Some("joined the server.".to_owned()),
        POLL_RESULT => Some(poll_result(&value["embeds"][0])),
        PINNED => Some("pinned a message.".to_owned()),
        CALL => Some(
            match value["call"]["ended_timestamp"].as_str().and_then(iso_ms) {
                Some(ended) => {
                    let started = value["id"].as_str().map_or(ended, snowflake_ms);
                    format!(
                        "started a call that lasted {}.",
                        lasted(ended.saturating_sub(started))
                    )
                }
                None => "started a call.".to_owned(),
            },
        ),
        _ => return None,
    };
    let author = &value["author"];
    let forwarded = value["message_reference"]["type"].as_u64() == Some(FORWARD);
    let shown = match &value["message_snapshots"][0]["message"] {
        snapshot @ Value::Object(_) if forwarded => snapshot,
        _ => value,
    };
    let interaction = Interaction::of(value);
    let quoted = interaction
        .as_ref()
        .and_then(|interaction| interaction_quotes(value, interaction));
    let replies = kind == REPLY
        || quoted.is_some()
        || (kind == CONTEXT_MENU_COMMAND && value["message_reference"]["message_id"].is_string());
    let reply = replies.then(|| match value.get("referenced_message") {
        Some(original @ Value::Object(_)) => Reply::of(original),
        Some(_) => Reply::Deleted,
        None => Reply::Unknown {
            id: value["message_reference"]["message_id"]
                .as_str()
                .or(quoted.as_deref())
                .unwrap_or_default()
                .into(),
        },
    });
    let attachments = shown["attachments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|attachment| {
            let kind = attachment["content_type"].as_str().unwrap_or_default();
            let image = kind.starts_with("image/");
            let video = kind.starts_with("video/");
            let url: Arc<str> = attachment["url"].as_str()?.into();
            let name = attachment["filename"].as_str()?;
            Some(Attachment {
                id: attachment["id"].as_str().map(Into::into),
                name: name.into(),
                size: attachment["size"].as_u64(),
                image,
                dimensions: (image || video)
                    .then(|| {
                        let side = |name: &str| u32::try_from(attachment[name].as_u64()?).ok();
                        Some((side("width")?, side("height")?))
                    })
                    .flatten(),
                preview_url: (image || video)
                    .then(|| scaled_url(attachment, PREVIEW_WIDTH, PREVIEW_HEIGHT, image))
                    .flatten(),
                view_url: image
                    .then(|| scaled_url(attachment, VIEW_WIDTH, VIEW_HEIGHT, true))
                    .flatten(),
                video_url: video.then(|| url.to_string()),
                link_url: None,
                animated: image && animated(attachment),
                url,
                still_url: None,
                shown: Shown::Message,
                spoiler: name.starts_with("SPOILER_")
                    || attachment["flags"].as_u64().unwrap_or_default() & IS_SPOILER != 0,
                description: alt_text(&attachment["description"]),
            })
        })
        .collect::<Vec<_>>();
    let reactions = value["reactions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|reaction| {
            let (key, emoji) = emoji(&reaction["emoji"])?;
            Some(Reaction {
                key,
                emoji,
                count: reaction["count"].as_u64().unwrap_or(1) as usize,
                me: reaction["me"].as_bool().unwrap_or(false),
            })
        })
        .collect();
    let mut content = shown["content"].as_str().unwrap_or_default().to_owned();
    let embeds = if shown["flags"].as_u64().unwrap_or_default() & SUPPRESS_EMBEDS == 0 {
        embed::parse(&shown["embeds"])
    } else {
        embed::parse(&Value::Null)
    };
    if embeds.hides.iter().any(|link| link == content.trim()) {
        content.clear();
    }
    let components = components::parse(&shown["components"]);
    let mut attachments =
        if shown["flags"].as_u64().unwrap_or_default() & components::IS_COMPONENTS_V2 == 0 {
            attachments
        } else {
            Vec::new()
        };
    let spoiled = spoils_links(&content);
    attachments.extend(embeds.pictures.into_iter().map(|mut picture| {
        picture.spoiler |= spoiled;
        picture
    }));
    for sticker in shown["sticker_items"].as_array().into_iter().flatten() {
        let (Some(id), Some(name)) = (sticker["id"].as_str(), sticker["name"].as_str()) else {
            continue;
        };
        let format = sticker["format_type"].as_u64().unwrap_or(STICKER_PNG);
        let url = ready::sticker(id, format);
        attachments.push(Attachment {
            id: None,
            name: name.into(),
            size: None,
            url: url.as_str().into(),
            image: true,
            dimensions: Some((STICKER_SIZE, STICKER_SIZE)),
            preview_url: Some(url.clone()),
            view_url: Some(url),
            still_url: None,
            video_url: None,
            link_url: None,
            animated: false,
            shown: Shown::Sticker,
            spoiler: false,
            description: None,
        });
    }
    attachments.extend(components.media);
    Some(Message {
        id: value["id"].as_str()?.into(),
        channel_id: value["channel_id"].as_str().unwrap_or_default().into(),
        application_id: value["application_id"].as_str().map(str::to_owned),
        flags: value["flags"].as_u64().unwrap_or_default(),
        nonce: match &value["nonce"] {
            Value::String(nonce) => Some(nonce.clone()),
            Value::Number(nonce) => Some(nonce.to_string()),
            _ => None,
        },
        author_id: author["id"].as_str()?.into(),
        author: author_name(value).into(),
        bot: author["bot"].as_bool().unwrap_or(false),
        verified_app: is_verified_app(author),
        content,
        notice: system.as_ref().and_then(|_| match kind {
            PINNED => Some(Notice::Pinned(
                value["message_reference"]["message_id"]
                    .as_str()
                    .map(str::to_owned),
            )),
            MEMBER_JOIN => Some(Notice::Joined),
            THREAD_CREATED => Some(Notice::ThreadStarted),
            CALL => Some(Notice::Call),
            POLL_RESULT => Some(Notice::PollResult(poll_outcome(value))),
            _ => None,
        }),
        system,
        edited: value["edited_timestamp"].is_string(),
        reply,
        attachments,
        embeds: embeds.embeds,
        components: components.cards,
        reactions,
        editable: matches!(kind, DEFAULT | REPLY) && !forwarded && value["poll"].is_null(),
        mentions: ids(&value["mentions"], |user| user["id"].as_str()),
        mention_roles: ids(&value["mention_roles"], Value::as_str),
        mention_everyone: value["mention_everyone"].as_bool().unwrap_or(false),
        thread: match kind {
            THREAD_CREATED => {
                value["message_reference"]["channel_id"]
                    .as_str()
                    .map(|id| ThreadLink {
                        id: id.to_owned(),
                        name: value["content"].as_str().unwrap_or_default().to_owned(),
                        ..Default::default()
                    })
            }
            _ => ThreadLink::of(&value["thread"])
                .filter(|thread| value["channel_id"].as_str() != Some(thread.id.as_str())),
        },
        pinned: value["pinned"].as_bool().unwrap_or(false),
        forwarded,
        forwardable: written(kind)
            && value["flags"].as_u64().unwrap_or_default() & !FORWARDABLE_FLAGS == 0
            && [
                "poll",
                "call",
                "activity",
                "activity_instance",
                "shared_client_theme",
            ]
            .iter()
            .all(|field| value[*field].is_null()),
        undeletable: kind == CALL,
        invoker: invoker(&value["interaction_metadata"]),
        interaction,
        poll: Poll::of(&shown["poll"]),
        ephemeral: value["flags"].as_u64().unwrap_or_default() & EPHEMERAL != 0,
        loading: value["flags"].as_u64().unwrap_or_default() & LOADING != 0,
        voice: VoiceMessage::of(shown),
    })
}

fn interaction_quotes(value: &Value, interaction: &Interaction) -> Option<String> {
    let id = value["id"].as_str();
    if value["type"].as_u64() == Some(CONTEXT_MENU_COMMAND)
        && interaction.command_type == Some(MESSAGE_COMMAND)
    {
        return value["message_reference"]["message_id"]
            .as_str()
            .or(interaction.target_message_id.as_deref())
            .map(str::to_owned);
    }
    interaction
        .interacted_message_id
        .clone()
        .filter(|interacted| Some(interacted.as_str()) != id)
}

fn invoker(interaction: &Value) -> Option<String> {
    let owners = interaction["authorizing_integration_owners"].as_object()?;
    if owners.len() != 1 || !owners.contains_key(USER_INSTALL) {
        return None;
    }
    interaction["user"]["id"].as_str().map(str::to_owned)
}

fn poll_result(embed: &Value) -> String {
    let field = |name: &str| {
        embed["fields"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|field| field["name"] == name)
            .and_then(|field| field["value"].as_str())
    };
    let question = field("poll_question_text").unwrap_or_default();
    let total = field("total_votes").and_then(|votes| votes.parse::<u64>().ok());
    let winner = match (field("victor_answer_text"), field("victor_answer_votes")) {
        (Some(text), Some(votes)) => {
            let votes: u64 = votes.parse().unwrap_or_default();
            let emoji = field("victor_answer_emoji_name")
                .filter(|name| !name.is_empty() && field("victor_answer_emoji_id").is_none())
                .map(|name| format!("{name} "))
                .unwrap_or_default();
            let share = total
                .filter(|total| *total > 0)
                .map(|total| format!(" ({}%)", (votes * 100 + total / 2) / total))
                .unwrap_or_default();
            format!(
                "Winning answer: {emoji}{text}, {}{share}.",
                votes_text(votes)
            )
        }
        _ => "There was no winner.".to_owned(),
    };
    format!("'s poll \u{201c}{question}\u{201d} has closed. {winner}")
}

fn poll_emoji(id: Option<&str>, name: Option<&str>) -> Option<(String, Option<String>)> {
    let name = name.filter(|name| !name.is_empty());
    match id {
        Some(id) => Some((format!(":{}:", name.unwrap_or(id)), Some(id.to_owned()))),
        None => name.map(|name| (name.to_owned(), None)),
    }
}

fn poll_outcome(value: &Value) -> PollOutcome {
    let fields = value["embeds"][0]["fields"].as_array();
    let field = |name: &str| {
        let found = fields?.iter().find(|field| field["name"] == name)?;
        found["value"].as_str()
    };
    let number = |name: &str| field(name).and_then(|found| found.parse::<u64>().ok());
    let total = number("total_votes");
    let votes = number("victor_answer_votes").unwrap_or_default();
    let share = total
        .filter(|total| *total > 0)
        .map(|total| (votes * 100 + total / 2) / total);
    let won = field("victor_answer_id").is_some();
    let text = field("victor_answer_text").unwrap_or_default().to_owned();
    PollOutcome {
        question: field("poll_question_text").unwrap_or_default().to_owned(),
        message: value["message_reference"]["message_id"]
            .as_str()
            .map(str::to_owned),
        winner: share.filter(|_| won).map(|share| (text, share)),
        emoji: poll_emoji(
            field("victor_answer_emoji_id"),
            field("victor_answer_emoji_name"),
        ),
        tie: share.filter(|_| !won),
        unvoted: total == Some(0),
    }
}

pub fn votes_text(votes: u64) -> String {
    if votes == 1 {
        "1 vote".to_owned()
    } else {
        format!("{votes} votes")
    }
}

fn ids<'a>(list: &'a Value, id: impl Fn(&'a Value) -> Option<&'a str>) -> Vec<String> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(id)
        .map(str::to_owned)
        .collect()
}

fn spoils_links(content: &str) -> bool {
    let parts: Vec<&str> = content.split("||").collect();
    let pairs = parts.len().saturating_sub(1) / 2;
    parts
        .iter()
        .skip(1)
        .step_by(2)
        .take(pairs)
        .any(|inside| inside.contains("http"))
}

pub const PREVIEW_WIDTH: u64 = 550;
pub const PREVIEW_HEIGHT: u64 = 400;

pub const VIEW_WIDTH: u64 = 1920;
pub const VIEW_HEIGHT: u64 = 1200;

pub(crate) fn alt_text(description: &Value) -> Option<String> {
    description
        .as_str()
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

pub(crate) fn scaled_url(
    attachment: &Value,
    max_width: u64,
    max_height: u64,
    animated: bool,
) -> Option<String> {
    let url = attachment["proxy_url"].as_str()?;
    let (width, height) = (
        attachment["width"].as_u64()?,
        attachment["height"].as_u64()?,
    );
    if width == 0 || height == 0 {
        return None;
    }
    let scale = f64::min(
        1.0,
        f64::min(
            max_width as f64 / width as f64,
            max_height as f64 / height as f64,
        ),
    );
    let fit = |side: u64| ((side as f64 * scale).round() as u64).max(1);
    let separator = if url.contains('?') { '&' } else { '?' };
    let gif = attachment["content_type"].as_str() == Some("image/gif")
        || url
            .split('?')
            .next()
            .is_some_and(|path| path.ends_with(".gif"));
    let format = match (gif, animated) {
        (true, _) => "",
        (false, true) => "animated=true&format=webp&",
        (false, false) => "format=webp&",
    };
    Some(format!(
        "{url}{separator}{format}width={}&height={}",
        fit(width),
        fit(height)
    ))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomEmoji {
    pub name: String,
    pub id: String,
    pub animated: bool,
}

pub fn custom_emoji(content: &str) -> Vec<CustomEmoji> {
    let mut found: Vec<CustomEmoji> = Vec::new();
    let mut rest = content;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..end];
        let (animated, emoji) = match tag.strip_prefix("a:") {
            Some(emoji) => (true, emoji),
            None => (false, tag.strip_prefix(':').unwrap_or_default()),
        };
        if let Some((name, id)) = emoji.split_once(':')
            && !name.is_empty()
            && !id.is_empty()
            && id.bytes().all(|byte| byte.is_ascii_digit())
            && !found.iter().any(|known| known.id == id)
        {
            found.push(CustomEmoji {
                name: name.to_owned(),
                id: id.to_owned(),
                animated,
            });
        }
    }
    found
}

pub fn picked_emoji(picked: &str) -> (String, String) {
    match picked.split_once(':') {
        Some((name, id)) if !name.is_empty() && !id.is_empty() => {
            (format!(":{name}:"), picked.to_owned())
        }
        _ => (picked.to_owned(), picked.to_owned()),
    }
}

pub fn emoji(emoji: &Value) -> Option<(String, String)> {
    let name = emoji["name"].as_str()?;
    Some(match emoji["id"].as_str() {
        Some(id) => (format!(":{name}:"), format!("{name}:{id}")),
        None => (name.to_owned(), name.to_owned()),
    })
}

fn author_name(message: &Value) -> &str {
    message["member"]["nick"]
        .as_str()
        .or_else(|| ready::display_name(&message["author"]))
        .unwrap_or("Discord user")
}

pub fn is_verified_app(user: &Value) -> bool {
    user["public_flags"]
        .as_u64()
        .is_some_and(|flags| flags & (1 << 16) != 0)
}

pub fn is_official(user: &Value) -> bool {
    user["system"].as_bool() == Some(true)
        || user["public_flags"]
            .as_u64()
            .is_some_and(|flags| flags & (1 << 12) != 0)
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Tag {
    pub text: Arc<str>,
    pub badge: Option<Arc<str>>,
    #[serde(default)]
    pub guild: Option<NonZeroU64>,
}

impl Tag {
    pub fn parse(primary: &Value) -> Option<Self> {
        if primary["identity_enabled"].as_bool() != Some(true) {
            return None;
        }
        let guild = primary["identity_guild_id"].as_str()?;
        let guild_id = guild.parse::<NonZeroU64>().ok()?;
        let text = primary["tag"]
            .as_str()
            .map(str::trim)
            .filter(|t| !t.is_empty())?;
        Some(Self {
            text: text.into(),
            badge: primary["badge"]
                .as_str()
                .filter(|hash| !hash.is_empty())
                .map(|hash| ready::guild_tag_badge(guild, hash).into()),
            guild: Some(guild_id),
        })
    }
}

type SavedTag = (String, Option<String>, Arc<str>, Option<Arc<str>>);

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct SavedNames {
    users: Vec<(String, String)>,
    nicknames: Vec<(String, String, String)>,
    members: Vec<(String, String)>,
    avatars: Vec<(String, String)>,
    member_avatars: Vec<(String, String, String)>,
    roles: Vec<(String, String, Vec<String>)>,
    #[serde(default)]
    usernames: Vec<(String, String)>,
    #[serde(default)]
    bots: Vec<String>,
    #[serde(default)]
    verified_apps: Vec<String>,
    #[serde(default, skip_serializing)]
    tags: Vec<(String, Arc<str>, Option<Arc<str>>)>,
    #[serde(default)]
    server_tags: Vec<SavedTag>,
    #[serde(default)]
    decorations: Vec<(String, String)>,
    #[serde(default)]
    nameplates: Vec<(String, String, String)>,
    #[serde(default)]
    member_decorations: Vec<(String, String, String)>,
    #[serde(default)]
    member_nameplates: Vec<(String, String, String, String)>,
    #[serde(default)]
    styles: Vec<(String, Style)>,
    #[serde(default)]
    member_styles: Vec<(String, String, Style)>,
}

pub struct SavingNames<'a>(&'a Names);

impl serde::Serialize for SavingNames<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        struct List<F>(F);
        impl<F: Fn() -> I, I: Iterator<Item: serde::Serialize>> serde::Serialize for List<F> {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_seq((self.0)())
            }
        }
        let names = self.0;
        let mut saved = serializer.serialize_struct("SavedNames", 15)?;
        saved.serialize_field(
            "users",
            &List(|| names.users.iter().map(|(user, name)| (Text(*user), name))),
        )?;
        saved.serialize_field(
            "nicknames",
            &List(|| {
                names
                    .nicknames
                    .iter()
                    .map(|((guild, user), nick)| (Text(*guild), Text(*user), nick))
            }),
        )?;
        saved.serialize_field(
            "members",
            &List(|| {
                names
                    .members
                    .iter()
                    .map(|(guild, user)| (Text(*guild), Text(*user)))
            }),
        )?;
        saved.serialize_field(
            "avatars",
            &List(|| names.avatars.iter().map(|(user, hash)| (Text(*user), hash))),
        )?;
        saved.serialize_field(
            "member_avatars",
            &List(|| {
                names
                    .member_avatars
                    .iter()
                    .map(|((guild, user), avatar)| (Text(*guild), Text(*user), avatar))
            }),
        )?;
        saved.serialize_field(
            "roles",
            &List(|| {
                names
                    .roles
                    .iter()
                    .map(|((guild, user), roles)| (Text(*guild), Text(*user), roles))
            }),
        )?;
        saved.serialize_field(
            "usernames",
            &List(|| {
                names
                    .usernames
                    .iter()
                    .map(|(user, name)| (Text(*user), name))
            }),
        )?;
        saved.serialize_field("bots", &List(|| names.bots.iter().copied().map(Text)))?;
        let apps = List(|| names.verified_apps.iter().copied().map(Text));
        saved.serialize_field("verified_apps", &apps)?;
        saved.serialize_field(
            "server_tags",
            &List(|| {
                names.tags.iter().map(|(user, tag)| {
                    let guild = tag.guild.map(|guild| Text(guild.get()));
                    (Text(*user), guild, &tag.text, &tag.badge)
                })
            }),
        )?;
        saved.serialize_field(
            "decorations",
            &List(|| {
                names
                    .decorations
                    .iter()
                    .map(|(user, sku)| (Text(*user), Text(*sku)))
            }),
        )?;
        saved.serialize_field(
            "nameplates",
            &List(|| {
                names
                    .nameplates
                    .iter()
                    .map(|(user, plate)| (Text(*user), Text(plate.sku), plate.palette_name()))
            }),
        )?;
        saved.serialize_field(
            "member_decorations",
            &List(|| {
                names
                    .member_decorations
                    .iter()
                    .map(|((guild, user), sku)| (Text(*guild), Text(*user), Text(*sku)))
            }),
        )?;
        saved.serialize_field(
            "member_nameplates",
            &List(|| {
                names
                    .member_nameplates
                    .iter()
                    .map(|((guild, user), plate)| {
                        (
                            Text(*guild),
                            Text(*user),
                            Text(plate.sku),
                            plate.palette_name(),
                        )
                    })
            }),
        )?;
        saved.serialize_field(
            "styles",
            &List(|| {
                names
                    .styles
                    .iter()
                    .map(|(user, style)| (Text(*user), style))
            }),
        )?;
        saved.serialize_field(
            "member_styles",
            &List(|| {
                names
                    .member_styles
                    .iter()
                    .map(|((guild, user), style)| (Text(*guild), Text(*user), style))
            }),
        )?;
        saved.end()
    }
}

type Id = u64;

fn id(text: &str) -> Option<Id> {
    text.parse().ok()
}

fn member_key(guild: &str, user: &str) -> Option<(Id, Id)> {
    Some((id(guild)?, id(user)?))
}

struct Text(Id);

impl serde::Serialize for Text {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(&self.0)
    }
}

#[derive(Default)]
pub struct Names {
    users: HashMap<Id, String>,
    usernames: HashMap<Id, String>,
    bots: HashSet<Id>,
    verified_apps: HashSet<Id>,
    nicknames: HashMap<(Id, Id), String>,
    friend_nicknames: HashMap<Id, String>,
    members: HashSet<(Id, Id)>,
    avatars: HashMap<Id, String>,
    tags: HashMap<Id, Tag>,
    officials: HashSet<Id>,
    member_avatars: HashMap<(Id, Id), String>,
    decorations: HashMap<Id, Id>,
    nameplates: HashMap<Id, Plate>,
    member_decorations: HashMap<(Id, Id), Id>,
    member_nameplates: HashMap<(Id, Id), Plate>,
    styles: HashMap<Id, Style>,
    member_styles: HashMap<(Id, Id), Style>,
    collectible_pictures: Mutex<HashMap<Id, Arc<str>>>,
    roles: HashMap<(Id, Id), Arc<[String]>>,
    timeouts: HashMap<(Id, Id), u64>,
    boosts: HashMap<(Id, Id), u64>,
    joins: HashMap<(Id, Id), u64>,
    version: u64,
    seen: HashMap<Id, AtomicU64>,
    ticks: AtomicU64,
}

const KEPT_PEOPLE: usize = 20_000;

fn changed<K: std::hash::Hash + Eq, V: PartialEq>(
    map: &mut HashMap<K, V>,
    key: K,
    value: Option<V>,
) -> bool {
    match value {
        Some(value) if map.get(&key) == Some(&value) => false,
        Some(value) => {
            map.insert(key, value);
            true
        }
        None => map.remove(&key).is_some(),
    }
}

impl Names {
    pub fn saving(&self) -> SavingNames<'_> {
        SavingNames(self)
    }

    pub fn restore(saved: SavedNames) -> Self {
        let keyed = |list: Vec<(String, String, String)>| {
            list.into_iter()
                .filter_map(|(guild, user, value)| Some((member_key(&guild, &user)?, value)))
                .collect()
        };
        let by_user = |list: Vec<(String, String)>| {
            list.into_iter()
                .filter_map(|(user, value)| Some((id(&user)?, value)))
                .collect()
        };
        let mut names = Self {
            users: by_user(saved.users),
            nicknames: keyed(saved.nicknames),
            members: saved
                .members
                .iter()
                .filter_map(|(guild, user)| member_key(guild, user))
                .collect(),
            avatars: by_user(saved.avatars),
            member_avatars: keyed(saved.member_avatars),
            roles: saved
                .roles
                .into_iter()
                .filter_map(|(guild, user, roles)| Some((member_key(&guild, &user)?, roles.into())))
                .collect(),
            usernames: by_user(saved.usernames),
            bots: saved.bots.iter().filter_map(|user| id(user)).collect(),
            verified_apps: saved
                .verified_apps
                .iter()
                .filter_map(|user| id(user))
                .collect(),
            tags: saved
                .tags
                .into_iter()
                .map(|(user, text, badge)| (user, None, text, badge))
                .chain(saved.server_tags)
                .filter_map(|(user, guild, text, badge)| {
                    let guild = guild.and_then(|guild| guild.parse().ok());
                    Some((id(&user)?, Tag { text, badge, guild }))
                })
                .collect(),
            decorations: saved
                .decorations
                .iter()
                .filter_map(|(user, sku)| Some((id(user)?, id(sku)?)))
                .collect(),
            nameplates: saved
                .nameplates
                .iter()
                .filter_map(|(user, sku, palette)| {
                    Some((id(user)?, Plate::restore(id(sku)?, palette)))
                })
                .collect(),
            member_decorations: saved
                .member_decorations
                .iter()
                .filter_map(|(guild, user, sku)| Some((member_key(guild, user)?, id(sku)?)))
                .collect(),
            member_nameplates: saved
                .member_nameplates
                .iter()
                .filter_map(|(guild, user, sku, palette)| {
                    Some((member_key(guild, user)?, Plate::restore(id(sku)?, palette)))
                })
                .collect(),
            styles: saved
                .styles
                .into_iter()
                .filter_map(|(user, style)| Some((id(&user)?, style)))
                .collect(),
            member_styles: saved
                .member_styles
                .into_iter()
                .filter_map(|(guild, user, style)| Some((member_key(&guild, &user)?, style)))
                .collect(),
            ..Self::default()
        };
        let people: HashSet<Id> = names
            .users
            .keys()
            .chain(names.avatars.keys())
            .chain(names.usernames.keys())
            .chain(names.members.iter().map(|(_, user)| user))
            .copied()
            .collect();
        names.seen = people
            .into_iter()
            .zip(1..)
            .map(|(user, at)| (user, AtomicU64::new(at)))
            .collect();
        names.ticks = AtomicU64::new(names.seen.len() as u64);
        if names.seen.len() > KEPT_PEOPLE {
            names.forget();
        }
        names
    }

    fn touch(&self, user: Id) -> bool {
        let Some(at) = self.seen.get(&user) else {
            return false;
        };
        at.store(self.ticks.fetch_add(1, Relaxed) + 1, Relaxed);
        true
    }

    fn saw(&mut self, user: Id) -> bool {
        if self.touch(user) {
            return true;
        }
        let now = self.ticks.fetch_add(1, Relaxed) + 1;
        self.seen.insert(user, AtomicU64::new(now));
        if self.seen.len() > KEPT_PEOPLE {
            self.forget();
        }
        false
    }

    fn forget(&mut self) {
        let mut times: Vec<u64> = self.seen.values().map(|at| at.load(Relaxed)).collect();
        let quarter = times.len() / 4;
        let (_, &mut until, _) = times.select_nth_unstable(quarter);
        self.seen.retain(|_, at| *at.get_mut() > until);
        let seen = &self.seen;
        self.users.retain(|user, _| seen.contains_key(user));
        self.usernames.retain(|user, _| seen.contains_key(user));
        self.bots.retain(|user| seen.contains_key(user));
        self.verified_apps.retain(|user| seen.contains_key(user));
        self.officials.retain(|user| seen.contains_key(user));
        self.avatars.retain(|user, _| seen.contains_key(user));
        self.tags.retain(|user, _| seen.contains_key(user));
        self.decorations.retain(|user, _| seen.contains_key(user));
        self.nameplates.retain(|user, _| seen.contains_key(user));
        self.styles.retain(|user, _| seen.contains_key(user));
        self.member_decorations
            .retain(|(_, user), _| seen.contains_key(user));
        self.member_nameplates
            .retain(|(_, user), _| seen.contains_key(user));
        self.member_styles
            .retain(|(_, user), _| seen.contains_key(user));
        self.nicknames
            .retain(|(_, user), _| seen.contains_key(user));
        self.members.retain(|(_, user)| seen.contains_key(user));
        self.member_avatars
            .retain(|(_, user), _| seen.contains_key(user));
        self.roles.retain(|(_, user), _| seen.contains_key(user));
        self.timeouts.retain(|(_, user), _| seen.contains_key(user));
        self.boosts.retain(|(_, user), _| seen.contains_key(user));
        self.joins.retain(|(_, user), _| seen.contains_key(user));
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn learn_user(&mut self, user: &Value) {
        let Some(id) = user["id"].as_str().and_then(id) else {
            return;
        };
        let known = self.saw(id);
        let mut learned = false;
        if let Some(name) = ready::display_name(user) {
            learned |= changed(&mut self.users, id, Some(name.to_owned()));
        }
        if let Some(username) = user["username"].as_str() {
            self.usernames.insert(id, username.to_owned());
        }
        if user.get("system").is_some() || user.get("public_flags").is_some() {
            if is_official(user) {
                self.officials.insert(id);
            } else {
                self.officials.remove(&id);
            }
        }
        if user.get("public_flags").is_some() {
            match is_verified_app(user) {
                true => self.verified_apps.insert(id),
                false => self.verified_apps.remove(&id),
            };
        }
        match user["bot"].as_bool() {
            Some(true) => {
                self.bots.insert(id);
            }
            Some(false) => {
                self.bots.remove(&id);
            }
            None => {}
        }
        match user.get("avatar") {
            Some(Value::String(hash)) => {
                learned |= changed(&mut self.avatars, id, Some(hash.clone()));
            }
            Some(Value::Null) => learned |= changed(&mut self.avatars, id, None),
            _ => {}
        }
        match user.get("primary_guild") {
            Some(primary @ Value::Object(_)) => {
                learned |= changed(&mut self.tags, id, Tag::parse(primary));
            }
            Some(Value::Null) => learned |= changed(&mut self.tags, id, None),
            _ => {}
        }
        if let Some(data) = user.get("avatar_decoration_data") {
            learned |= changed(
                &mut self.decorations,
                id,
                collectibles::decoration_sku(data),
            );
        }
        if let Some(equipped) = user.get("collectibles") {
            let plate = Plate::parse(&equipped["nameplate"]);
            learned |= changed(&mut self.nameplates, id, plate);
        }
        if let Some(style) = user.get("display_name_styles") {
            learned |= changed(&mut self.styles, id, Style::parse(style));
        }
        self.version += u64::from(known && learned);
    }

    pub fn learn_member(&mut self, guild: &str, member: &Value) {
        let user = member["user_id"]
            .as_str()
            .or_else(|| member["user"]["id"].as_str())
            .and_then(id);
        let known = user.is_some_and(|user| self.seen.contains_key(&user));
        self.learn_user(&member["user"]);
        let (Some(user), Some(guild)) = (user, id(guild)) else {
            return;
        };
        self.saw(user);
        let key = (guild, user);
        let nick = member["nick"].as_str().map(str::to_owned);
        let mut learned = changed(&mut self.nicknames, key, nick);
        let avatar = member["avatar"].as_str().map(str::to_owned);
        learned |= changed(&mut self.member_avatars, key, avatar);
        if let Some(roles) = member["roles"].as_array() {
            let roles: Arc<[String]> = roles
                .iter()
                .filter_map(|role| role.as_str().map(str::to_owned))
                .collect();
            learned |= changed(&mut self.roles, key, Some(roles));
        }
        if let Some(data) = member.get("avatar_decoration_data") {
            learned |= changed(
                &mut self.member_decorations,
                key,
                collectibles::decoration_sku(data),
            );
        }
        if let Some(equipped) = member.get("collectibles") {
            let plate = Plate::parse(&equipped["nameplate"]);
            learned |= changed(&mut self.member_nameplates, key, plate);
        }
        if let Some(style) = member.get("display_name_styles") {
            learned |= changed(&mut self.member_styles, key, Style::parse(style));
        }
        if let Some(until) = member.get("communication_disabled_until") {
            let until = until.as_str().and_then(iso_ms);
            changed(&mut self.timeouts, key, until);
        }
        if let Some(since) = member.get("premium_since") {
            let since = since.as_str().and_then(iso_ms);
            changed(&mut self.boosts, key, since);
        }
        if let Some(joined) = member.get("joined_at") {
            let rejoined = member["flags"].as_u64().is_some_and(|flags| flags & 1 != 0);
            let joined = joined.as_str().and_then(iso_ms).filter(|_| !rejoined);
            changed(&mut self.joins, key, joined);
        }
        self.members.insert(key);
        self.version += u64::from(known && learned);
    }

    pub fn forget_member(&mut self, guild: &str, user: &str) {
        let Some(key) = member_key(guild, user) else {
            return;
        };
        let learned = self.nicknames.remove(&key).is_some()
            | self.member_avatars.remove(&key).is_some()
            | self.roles.remove(&key).is_some()
            | self.member_decorations.remove(&key).is_some()
            | self.member_nameplates.remove(&key).is_some()
            | self.member_styles.remove(&key).is_some();
        self.timeouts.remove(&key);
        self.boosts.remove(&key);
        self.joins.remove(&key);
        self.members.remove(&key);
        self.version += u64::from(learned);
    }

    pub fn timed_out_until(&self, guild: &str, user: &str) -> Option<u64> {
        self.timeouts.get(&member_key(guild, user)?).copied()
    }

    pub fn boosting_since(&self, guild: &str, user: &str) -> Option<u64> {
        self.boosts.get(&member_key(guild, user)?).copied()
    }

    pub fn joined_at(&self, guild: &str, user: &str) -> Option<u64> {
        self.joins.get(&member_key(guild, user)?).copied()
    }

    pub fn members_with_role(&self, guild: &str, role: &str) -> Vec<String> {
        let Some(guild) = id(guild) else {
            return Vec::new();
        };
        let mut members: Vec<String> = self
            .roles
            .iter()
            .filter(|((server, _), roles)| {
                *server == guild && roles.iter().any(|held| held == role)
            })
            .map(|((_, user), _)| user.to_string())
            .collect();
        members.sort();
        members
    }

    pub fn roles(&self, guild: &str, user: &str) -> &[String] {
        self.shared(guild, user).map_or(&[], |roles| roles)
    }

    pub fn shared_roles(&self, guild: &str, user: &str) -> Option<Arc<[String]>> {
        self.shared(guild, user).cloned()
    }

    fn shared(&self, guild: &str, user: &str) -> Option<&Arc<[String]>> {
        let key = member_key(guild, user)?;
        self.touch(key.1);
        self.roles.get(&key)
    }

    pub fn learn_message(&mut self, guild: Option<&str>, message: &Value) {
        self.learn_with_member(guild, &message["author"], &message["member"]);
        if message["referenced_message"].is_object() {
            self.learn_message(guild, &message["referenced_message"]);
        }
        for user in message["mentions"].as_array().into_iter().flatten() {
            self.learn_with_member(guild, user, &user["member"]);
        }
    }

    fn learn_with_member(&mut self, guild: Option<&str>, user: &Value, member: &Value) {
        match (guild, member) {
            (Some(guild), Value::Object(member)) => {
                let mut member = Value::Object(member.clone());
                member["user"] = user.clone();
                self.learn_member(guild, &member);
            }
            _ => self.learn_user(user),
        }
    }

    pub fn has_verified_app(&self, user: &str) -> bool {
        id(user).is_some_and(|user| self.verified_apps.contains(&user))
    }

    pub fn is_bot(&self, user: &str) -> bool {
        id(user).is_some_and(|user| self.bots.contains(&user))
    }

    pub fn knows_member(&self, guild: &str, user: &str) -> bool {
        member_key(guild, user).is_some_and(|key| self.members.contains(&key))
    }

    pub fn find_users(&self, query: &str) -> Vec<String> {
        let query = query.to_lowercase();
        let mut found: Vec<(bool, &String, String)> = self
            .users
            .iter()
            .filter_map(|(id, name)| {
                let lower = name.to_lowercase();
                let starts = lower.starts_with(&query);
                let later = lower
                    .split_whitespace()
                    .skip(1)
                    .any(|word| word.starts_with(&query));
                (starts || later).then(|| (!starts, name, id.to_string()))
            })
            .collect();
        found.sort();
        found.into_iter().map(|(_, _, id)| id).collect()
    }

    pub fn user_name(&self, user: &str) -> Option<&str> {
        let user = id(user)?;
        self.touch(user);
        self.users.get(&user).map(String::as_str)
    }

    pub fn username(&self, user: &str) -> Option<&str> {
        self.usernames.get(&id(user)?).map(String::as_str)
    }

    pub fn nickname(&self, guild: &str, user: &str) -> Option<&str> {
        self.nicknames
            .get(&member_key(guild, user)?)
            .map(String::as_str)
    }

    pub fn name(&self, guild: &str, user: &str) -> Option<&str> {
        let user_id = id(user)?;
        self.touch(user_id);
        id(guild)
            .and_then(|guild| self.nicknames.get(&(guild, user_id)))
            .or_else(|| self.friend_nicknames.get(&user_id))
            .or_else(|| self.users.get(&user_id))
            .map(String::as_str)
    }

    pub fn server_name(&self, guild: &str, user: &str) -> Option<&str> {
        self.nickname(guild, user).or_else(|| self.user_name(user))
    }

    pub fn set_friend_nickname(&mut self, user: &str, nickname: Option<String>) {
        let Some(user_id) = id(user) else {
            return;
        };
        let known = self.seen.contains_key(&user_id);
        let learned = changed(&mut self.friend_nicknames, user_id, nickname);
        self.version += u64::from(known && learned);
    }

    pub fn avatar(&self, guild: Option<&str>, user: &str) -> String {
        let user_id = id(user);
        if let Some(user_id) = user_id {
            self.touch(user_id);
        }
        if let Some(guild) = guild
            && let Some(hash) =
                member_key(guild, user).and_then(|key| self.member_avatars.get(&key))
        {
            return ready::member_avatar(guild, user, hash);
        }
        let hash = user_id.and_then(|user| self.avatars.get(&user));
        ready::avatar(user, hash.map(String::as_str))
    }

    pub fn is_official(&self, user: &str) -> bool {
        id(user).is_some_and(|user| self.officials.contains(&user))
    }

    pub fn server_tag(&self, user: &str) -> Option<&Tag> {
        let user = id(user)?;
        self.touch(user);
        self.tags.get(&user)
    }

    pub fn decoration(&self, guild: Option<&str>, user: &str) -> Option<Arc<str>> {
        Some(self.collectible_picture(self.decoration_sku(guild, user)?))
    }

    pub fn decoration_sku(&self, guild: Option<&str>, user: &str) -> Option<Id> {
        let user_id = id(user)?;
        self.touch(user_id);
        guild
            .and_then(|guild| member_key(guild, user))
            .and_then(|key| self.member_decorations.get(&key))
            .or_else(|| self.decorations.get(&user_id))
            .copied()
    }

    fn collectible_picture(&self, sku: Id) -> Arc<str> {
        self.collectible_pictures
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(sku)
            .or_insert_with(|| collectibles::picture(sku).into())
            .clone()
    }

    pub fn nameplate(&self, guild: Option<&str>, user: &str) -> Option<Nameplate> {
        let plate = self.plate(guild, user)?;
        Some(plate.shown(self.collectible_picture(plate.sku)))
    }

    pub fn plate(&self, guild: Option<&str>, user: &str) -> Option<Plate> {
        let user_id = id(user)?;
        self.touch(user_id);
        guild
            .and_then(|guild| member_key(guild, user))
            .and_then(|key| self.member_nameplates.get(&key))
            .or_else(|| self.nameplates.get(&user_id))
            .copied()
    }

    pub fn style(&self, guild: Option<&str>, user: &str) -> Option<Style> {
        let user_id = id(user)?;
        self.touch(user_id);
        guild
            .and_then(|guild| member_key(guild, user))
            .and_then(|key| self.member_styles.get(&key))
            .or_else(|| self.styles.get(&user_id))
            .copied()
    }

    pub fn avatar_hash(&self, user: &str) -> Option<&str> {
        let user = id(user)?;
        self.touch(user);
        self.avatars.get(&user).map(String::as_str)
    }

    pub fn render(&self, server: Option<&Server>, content: &str) -> String {
        self.render_tags(server, content, |_, _, _| {})
    }

    pub fn render_mentions(
        &self,
        server: Option<&Server>,
        content: &str,
    ) -> (String, Vec<Mention>) {
        let mut mentions: Vec<Mention> = Vec::new();
        let rendered = self.render_tags(server, content, |tag, at, text| {
            let target = if tag == "@everyone" || tag == "@here" {
                MentionTarget::Everyone
            } else if let Some(id) = tag.strip_prefix("@&") {
                MentionTarget::Role(id.to_owned())
            } else if let Some(id) = tag.strip_prefix("@!").or_else(|| tag.strip_prefix('@')) {
                MentionTarget::User(id.to_owned())
            } else if let Some(id) = tag.strip_prefix('#') {
                if server.is_none_or(|server| server.channel_name(id).is_none()) {
                    return;
                }
                MentionTarget::Channel(id.to_owned())
            } else {
                return;
            };
            match mentions
                .iter_mut()
                .find(|known| known.target == target && known.text == text)
            {
                Some(known) => known.at.push(at),
                None => mentions.push(Mention {
                    text: text.to_owned(),
                    target,
                    at: vec![at],
                }),
            }
        });
        (rendered, mentions)
    }

    fn render_tags(
        &self,
        server: Option<&Server>,
        content: &str,
        mut rendered_tag: impl FnMut(&str, usize, &str),
    ) -> String {
        let guild = server.map_or("", |server| server.id.as_str());
        let mut rendered = String::with_capacity(content.len());
        let mut rest = content;
        while let Some(start) = rest.find('<') {
            push_text(&mut rendered, &rest[..start], &mut rendered_tag);
            rest = &rest[start..];
            let Some(end) = rest.find('>') else {
                break;
            };
            let tag = &rest[1..end];
            match self.tag(server, guild, tag) {
                Some(text) => {
                    rendered_tag(tag, rendered.len(), &text);
                    rendered.push_str(&text);
                    rest = &rest[end + 1..];
                }
                None => {
                    rendered.push('<');
                    rest = &rest[1..];
                }
            }
        }
        push_text(&mut rendered, rest, &mut rendered_tag);
        rendered
    }

    fn tag(&self, server: Option<&Server>, guild: &str, tag: &str) -> Option<String> {
        let digits = |id: &str| !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit());
        if let Some(id) = tag.strip_prefix("@&") {
            digits(id).then(|| {
                let name = server.and_then(|server| server.role_names.get(id));
                format!("@{}", name.map_or("rôle inconnu", String::as_str))
            })
        } else if let Some(id) = tag.strip_prefix("@!").or_else(|| tag.strip_prefix('@')) {
            digits(id).then(|| format!("@{}", self.name(guild, id).unwrap_or("Discord user")))
        } else if let Some(id) = tag.strip_prefix('#') {
            digits(id).then(|| {
                let name = server.and_then(|server| server.channel_name(id));
                format!("#{}", escape_markdown(name.unwrap_or("channel")))
            })
        } else if let Some(emoji) = tag.strip_prefix("a:").or_else(|| tag.strip_prefix(':')) {
            let (name, id) = emoji.split_once(':')?;
            (digits(id) && !name.is_empty()).then(|| format!(":{name}:"))
        } else if let Some(time) = tag.strip_prefix("t:") {
            timestamp_tag(time)
        } else {
            None
        }
    }
}

fn push_text(rendered: &mut String, text: &str, rendered_tag: &mut impl FnMut(&str, usize, &str)) {
    for (at, _) in text.match_indices('@') {
        let escaped = text[..at]
            .bytes()
            .rev()
            .take_while(|&byte| byte == b'\\')
            .count()
            % 2
            == 1;
        let group = ["@everyone", "@here"]
            .into_iter()
            .find(|group| text[at..].starts_with(group));
        if let Some(group) = group
            && !escaped
        {
            rendered_tag(group, rendered.len() + at, group);
        }
    }
    rendered.push_str(text);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    pub text: String,
    pub target: MentionTarget,
    pub at: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MentionTarget {
    User(String),
    Role(String),
    Channel(String),
    Everyone,
}

fn escape_markdown(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len() + 8);
    for character in text.chars() {
        if character.is_ascii_punctuation() {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

pub fn render_timestamps(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<t:") {
        out.push_str(&rest[..start]);
        let tag = &rest[start + 3..];
        let parsed = tag
            .find('>')
            .and_then(|end| Some((timestamp_tag(&tag[..end])?, end)));
        match parsed {
            Some((time, end)) => {
                out.push_str(&time);
                rest = &tag[end + 1..];
            }
            None => {
                out.push_str("<t:");
                rest = tag;
            }
        }
    }
    out.push_str(rest);
    out
}

fn timestamp_tag(tag: &str) -> Option<String> {
    let mut parts = tag.split(':');
    let seconds = parts.next()?;
    let digits = seconds.strip_prefix('-').unwrap_or(seconds);
    if digits.is_empty() || digits.len() > 17 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds = seconds.parse::<i64>().ok()?;
    chrono::DateTime::from_timestamp(seconds, 0)?;
    let style = parts.next();
    if style
        .is_some_and(|style| !matches!(style, "t" | "T" | "d" | "D" | "f" | "F" | "s" | "S" | "R"))
    {
        return None;
    }
    parts.next().is_none().then(|| timestamp(seconds, style))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimestampFormat {
    pub twelve_hour: bool,
    pub short_date: &'static str,
    pub long_date: &'static str,
}

impl TimestampFormat {
    const DEFAULT: Self = Self {
        twelve_hour: false,
        short_date: "%d/%m/%Y",
        long_date: "%-d %B %Y",
    };
}

static TIMESTAMP_FORMAT: std::sync::RwLock<TimestampFormat> =
    std::sync::RwLock::new(TimestampFormat::DEFAULT);

pub fn set_timestamp_format(format: TimestampFormat) {
    *TIMESTAMP_FORMAT
        .write()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = format;
}

fn timestamp(seconds: i64, style: Option<&str>) -> String {
    let format = *TIMESTAMP_FORMAT
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    timestamp_at(seconds, style, chrono::Local::now().timestamp(), format)
}

fn timestamp_at(seconds: i64, style: Option<&str>, now: i64, format: TimestampFormat) -> String {
    let at = local(seconds);
    let (time, time_seconds) = if format.twelve_hour {
        ("%-I:%M %p", "%-I:%M:%S %p")
    } else {
        ("%H:%M", "%H:%M:%S")
    };
    let TimestampFormat {
        short_date,
        long_date,
        ..
    } = format;
    let pattern = match style {
        Some("t") => time.to_owned(),
        Some("T") => time_seconds.to_owned(),
        Some("d") => short_date.to_owned(),
        Some("D") => long_date.to_owned(),
        Some("F") => format!("%A, {long_date} {time}"),
        Some("s") => format!("{short_date} {time}"),
        Some("S") => format!("{short_date} {time_seconds}"),
        Some("R") => return relative(seconds - now),
        _ => format!("{long_date} {time}"),
    };
    at.format(&pattern).to_string()
}

fn relative(seconds: i64) -> String {
    let span = seconds.unsigned_abs() as f64;
    let days = span / 86_400.0;
    let rounded = |units: f64| units.round() as u64;
    let (minutes, hours, whole_days) =
        (rounded(span / 60.0), rounded(span / 3600.0), rounded(days));
    let (months, years) = (rounded(days / 30.436_875), rounded(days / 365.242_5));
    let words = if rounded(span) < 60 {
        "a few seconds".to_owned()
    } else if minutes <= 1 {
        "a minute".to_owned()
    } else if minutes < 60 {
        format!("{minutes} minutes")
    } else if hours <= 1 {
        "an hour".to_owned()
    } else if hours < 22 {
        format!("{hours} hours")
    } else if whole_days <= 1 {
        "a day".to_owned()
    } else if whole_days < 26 {
        format!("{whole_days} days")
    } else if months <= 1 {
        "a month".to_owned()
    } else if months < 11 {
        format!("{months} months")
    } else if years <= 1 {
        "a year".to_owned()
    } else {
        format!("{years} years")
    };
    if seconds >= 0 {
        format!("in {words}")
    } else {
        format!("{words} ago")
    }
}

pub fn date(ms: u64) -> String {
    local(i64::try_from(ms / 1000).unwrap_or(i64::MAX))
        .format("%-d %b %Y")
        .to_string()
}

fn local(seconds: i64) -> chrono::DateTime<chrono::Local> {
    chrono::DateTime::from_timestamp(seconds, 0)
        .unwrap_or_default()
        .with_timezone(&chrono::Local)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_server_names_someone_without_the_nickname_given_to_a_friend() {
        let mut names = super::Names::default();
        names.learn_user(&serde_json::json!({"id": "7", "global_name": "alice"}));
        names.set_friend_nickname("7", Some("Robin".into()));
        assert_eq!(names.server_name("10", "7"), Some("alice"));
        names.learn_member("10", &serde_json::json!({"user_id": "7", "nick": "Ali"}));
        assert_eq!(names.server_name("10", "7"), Some("Ali"));
    }

    #[test]
    fn a_pin_notice_links_to_the_message_pinned() {
        let notice = parse(&json!({
            "id": "5", "channel_id": "1", "type": 6, "content": "",
            "author": {"id": "2", "username": "bob"},
            "message_reference": {"channel_id": "1", "message_id": "4"},
        }))
        .unwrap();
        assert_eq!(notice.system.as_deref(), Some("pinned a message."));
        assert_eq!(notice.notice, Some(Notice::Pinned(Some("4".into()))));
        let joined = parse(&json!({
            "id": "6", "channel_id": "1", "type": 7, "content": "",
            "author": {"id": "2", "username": "bob"},
        }))
        .unwrap();
        assert_eq!(joined.notice, Some(Notice::Joined));
    }

    #[test]
    fn links_threads_and_shows_a_threads_first_message() {
        let started = parse(&json!({"id": "500", "type": 0, "channel_id": "11",
            "author": {"id": "2", "username": "bob"}, "content": "Who's in?",
            "thread": {"id": "500", "type": 11, "name": "Saturday", "message_count": 4,
                       "thread_metadata": {"archived": true}}}))
        .unwrap();
        assert_eq!(
            started.thread,
            Some(ThreadLink {
                id: "500".into(),
                name: "Saturday".into(),
                messages: 4,
                archived: true,
            })
        );
        let notice = parse(&json!({"id": "600", "type": 18, "channel_id": "11",
            "author": {"id": "2", "username": "bob"}, "content": "Sunday",
            "message_reference": {"channel_id": "700", "guild_id": "10"}}))
        .unwrap();
        assert_eq!(notice.system.as_deref(), Some("started a thread: Sunday."));
        assert_eq!(
            notice.thread.map(|thread| thread.id).as_deref(),
            Some("700")
        );
        let first = parse(&json!({"id": "501", "type": 21, "channel_id": "500",
            "author": {"id": "2", "username": "bob"}, "content": "",
            "message_reference": {"channel_id": "11", "message_id": "500"},
            "referenced_message": {"id": "500", "type": 0, "channel_id": "11",
                "author": {"id": "2", "username": "bob"}, "content": "Who's in?",
                "thread": {"id": "500", "name": "Saturday"}}}))
        .unwrap();
        assert_eq!(
            (first.id.as_str(), first.channel_id.as_str()),
            ("501", "500")
        );
        assert_eq!(first.content, "Who's in?");
        assert!(first.thread.is_none() && !first.editable && first.undeletable);
        assert!(
            parse(&json!({"id": "502", "type": 21, "channel_id": "500",
            "author": {"id": "2"}, "referenced_message": null}))
            .is_none()
        );
        let post = parse(&json!({"id": "800", "type": 0, "channel_id": "800",
            "author": {"id": "2", "username": "bob"}, "content": "An idea",
            "thread": {"id": "800", "name": "Idea"}}))
        .unwrap();
        assert!(post.thread.is_none());
    }

    #[test]
    fn knows_who_may_delete_an_apps_answer_and_a_call() {
        let answer = |owners: Value| {
            parse(&json!({"id": "900", "type": 20, "channel_id": "11",
                "author": {"id": "5", "username": "app", "bot": true}, "content": "Pong",
                "interaction_metadata": {"id": "901", "type": 2,
                    "user": {"id": "1", "username": "me"},
                    "authorizing_integration_owners": owners}}))
            .unwrap()
        };
        let mine = answer(json!({"1": "1"}));
        assert_eq!(mine.invoker.as_deref(), Some("1"));
        assert_eq!(
            mine.interaction
                .map(|interaction| interaction.id)
                .as_deref(),
            Some("901")
        );
        assert!(!mine.undeletable);
        assert_eq!(
            answer(json!({"0": "10", "1": "1"})).invoker,
            None,
            "installed in the server too"
        );
        assert_eq!(answer(json!({"0": "10"})).invoker, None);
        let call = parse(&json!({"id": "902", "type": 3, "channel_id": "11",
            "author": {"id": "1"}, "call": {"participants": ["1"]}}))
        .unwrap();
        assert!(call.undeletable && call.invoker.is_none());
    }

    #[test]
    fn says_how_long_calls_lasted() {
        let id = snowflake_at(DISCORD_EPOCH_MS + 120_000).to_string();
        let call = |ended: Value| {
            parse(
                &json!({"id": id, "type": 3, "author": {"id": "1"}, "call": {
                    "participants": ["1"], "ended_timestamp": ended,
                }}),
            )
            .and_then(|message| message.system)
        };
        assert_eq!(call(Value::Null).as_deref(), Some("started a call."));
        assert_eq!(
            call(json!("2015-01-01T00:07:10+00:00")).as_deref(),
            Some("started a call that lasted 5 minutes.")
        );
        assert_eq!(lasted(10_000), "a few seconds");
        assert_eq!(lasted(50 * 60_000), "an hour");
        assert_eq!(lasted(150 * 60_000), "3 hours");
    }

    #[test]
    fn parses_stickers_and_spoilers() {
        let message = parse(&json!({
            "id": "1300000000000000000",
            "type": 0,
            "content": "look ||https://example.com/cat.gif||",
            "author": {"id": "1", "username": "me"},
            "attachments": [
                {"filename": "SPOILER_cat.png", "url": "https://cdn/c.png", "content_type": "image/png"},
                {"filename": "dog.png", "flags": 8, "url": "https://cdn/d.png", "content_type": "image/png"},
                {"filename": "plain.png", "url": "https://cdn/p.png", "content_type": "image/png"},
            ],
            "embeds": [{"type": "image", "url": "https://example.com/cat.gif",
                "thumbnail": {"url": "https://example.com/cat.gif", "proxy_url": "https://media/cat.gif", "width": 100, "height": 100}}],
            "sticker_items": [
                {"id": "7", "name": "Wave", "format_type": 1},
                {"id": "8", "name": "Dance", "format_type": 4},
                {"id": "9", "name": "Spin", "format_type": 3},
            ],
        }))
        .unwrap();
        let spoilers: Vec<bool> = message.attachments.iter().map(|a| a.spoiler).collect();
        assert_eq!(&spoilers[..3], [true, true, false]);
        assert!(spoilers[3], "a spoiled link's preview is a spoiler too");
        let stickers: Vec<(&str, &str)> = message
            .attachments
            .iter()
            .filter(|attachment| attachment.shown == Shown::Sticker)
            .map(|attachment| (attachment.name.as_str(), &*attachment.url))
            .collect();
        assert_eq!(
            stickers,
            [
                ("Wave", "https://cdn.discordapp.com/stickers/7.png?size=160"),
                (
                    "Dance",
                    "https://media.discordapp.net/stickers/8.gif?size=160"
                ),
                ("Spin", "https://cdn.discordapp.com/stickers/9.json"),
            ]
        );
        assert_eq!(message.content, "look ||https://example.com/cat.gif||");
    }

    #[test]
    fn a_message_of_components_shows_its_files_only_through_them() {
        let file = |name: &str| {
            json!({"url": format!("https://cdn/{name}"), "proxy_url": format!("https://media/{name}"),
                   "width": 10, "height": 10, "content_type": "image/png"})
        };
        let message = parse(&json!({
            "id": "1", "channel_id": "2", "author": {"id": "3", "username": "discord"},
            "content": "", "flags": 1 << 15,
            "attachments": [{"filename": "a.png", "size": 1, "url": "https://cdn/a.png",
                             "proxy_url": "https://media/a.png", "content_type": "image/png"}],
            "components": [{"type": 17, "components": [
                {"type": 10, "content": "Hi"},
                {"type": 12, "items": [{"media": file("a.png")}]},
            ]}],
        }))
        .unwrap();
        assert_eq!(message.components.len(), 1);
        let shown: Vec<_> = message.attachments.iter().map(|a| a.shown).collect();
        assert_eq!(shown, [Shown::Component(0)]);
        let message = parse(&json!({
            "id": "1", "channel_id": "2", "author": {"id": "3", "username": "bot"},
            "content": "Done",
            "attachments": [{"filename": "a.txt", "size": 1, "url": "https://cdn/a.txt"}],
            "components": [{"type": 1, "components": [
                {"type": 2, "style": 5, "label": "Open", "url": "https://example.com"}]}],
        }))
        .unwrap();
        assert_eq!(message.attachments.len(), 1);
        assert_eq!(message.components[0].rows.len(), 1);
    }

    #[test]
    fn a_custom_reaction_picked_here_and_then_given_live_is_one_reaction() {
        let mut message = Message::default();
        let (key, api, add) = message.reaction_forms("PLS:5");
        assert_eq!((key.as_str(), api.as_str(), add), (":PLS:", "PLS:5", true));
        message.react(&key, &api, true, add);
        let (live_key, live_emoji) =
            emoji(&json!({"id": "5", "name": "PLS", "animated": true})).unwrap();
        message.react(&live_key, &live_emoji, true, true);
        assert_eq!(message.reactions.len(), 1);
        assert_eq!((message.reactions[0].count, message.reactions[0].me), (1, true));
        let (_, _, add) = message.reaction_forms("PLS:5");
        assert!(!add, "picking it again takes it back");
        assert_eq!(message.reaction_forms(":PLS:").1, "PLS:5");
    }

    #[test]
    fn parses_replies_attachments_and_reactions() {
        let message = parse(&json!({
            "id": "1300000000000000000",
            "channel_id": "11",
            "type": 19,
            "content": "hi <@2>",
            "author": {"id": "1", "username": "me", "global_name": "Me"},
            "member": {"nick": "Captain"},
            "edited_timestamp": "2026-10-06T10:00:00.000000+00:00",
            "referenced_message": {"id": "9", "author": {"id": "2", "username": "ann"}, "content": "hello"},
            "attachments": [{"id": "77", "filename": "cat.png", "size": 10, "url": "https://cdn/cat.png", "content_type": "image/png",
                "proxy_url": "https://media/cat.png?ex=1", "width": 1440, "height": 540},
                {"filename": "clip.mp4", "size": 99, "url": "https://cdn/clip.mp4", "content_type": "video/mp4",
                "proxy_url": "https://media/clip.mp4", "width": 1920, "height": 1080}],
            "reactions": [
                {"emoji": {"id": null, "name": "👍"}, "count": 2, "me": true},
                {"emoji": {"id": "5", "name": "pog"}, "count": 1, "me": false},
            ],
        }))
        .unwrap();
        assert_eq!(message.author, "Captain");
        assert!(message.edited && message.editable);
        assert_eq!(
            message.reply,
            Some(Reply::Message {
                id: "9".into(),
                author_id: "2".into(),
                author: "ann".into(),
                content: "hello".into()
            })
        );
        assert!(message.attachments[0].image);
        assert_eq!(message.attachments[0].id.as_deref(), Some("77"));
        assert_eq!(
            message.attachments[0].preview_url.as_deref(),
            Some("https://media/cat.png?ex=1&animated=true&format=webp&width=550&height=206")
        );
        assert_eq!(
            message.attachments[0].view_url.as_deref(),
            Some("https://media/cat.png?ex=1&animated=true&format=webp&width=1440&height=540"),
            "a small image isn't enlarged"
        );
        let video = &message.attachments[1];
        assert!(!video.image);
        assert_eq!(video.video_url.as_deref(), Some("https://cdn/clip.mp4"));
        assert_eq!(
            video.preview_url.as_deref(),
            Some("https://media/clip.mp4?format=webp&width=550&height=309")
        );
        assert_eq!(video.dimensions, Some((1920, 1080)));
        assert_eq!(message.attachments[0].video_url, None);
        assert_eq!(message.reactions[1].key, ":pog:");
        assert_eq!(message.reactions[1].emoji, "pog:5");
        assert_eq!(message.timestamp(), 1_730_014_552);

        let mut message = message;
        message.react("👍", "👍", true, false);
        assert_eq!(
            (message.reactions[0].count, message.reactions[0].me),
            (1, false)
        );
        message.react("pog", "pog:5", false, false);
        message.react(":pog:", "pog:5", false, false);
        assert_eq!(message.reactions.len(), 1);

        message.react("👍", "👍", true, true);
        message.react("👍", "👍", true, true);
        assert_eq!(
            (message.reactions[0].count, message.reactions[0].me),
            (2, true)
        );
        message.react("👍", "👍", true, false);
        message.react("👍", "👍", true, false);
        assert_eq!(
            (message.reactions[0].count, message.reactions[0].me),
            (1, false)
        );
        message.react("👍", "👍", false, true);
        assert_eq!(message.reactions[0].count, 2);

        assert!(parse(&json!({"id": "1", "type": 8, "author": {"id": "1"}})).is_none());
        let deleted = parse(
            &json!({"id": "1", "type": 19, "author": {"id": "1"}, "referenced_message": null}),
        );
        assert_eq!(deleted.unwrap().reply, Some(Reply::Deleted));
        let unknown = parse(&json!({"id": "1", "type": 19, "author": {"id": "1"},
            "message_reference": {"channel_id": "11", "message_id": "500"}}));
        assert_eq!(
            unknown.unwrap().reply,
            Some(Reply::Unknown { id: "500".into() })
        );
    }

    #[test]
    fn shows_what_a_forward_carries() {
        let message = parse(&json!({
            "id": "1300000000000000000",
            "channel_id": "11",
            "type": 0,
            "content": "",
            "author": {"id": "1", "username": "me"},
            "attachments": [],
            "embeds": [],
            "message_reference": {"type": 1, "channel_id": "12", "message_id": "9", "guild_id": "10"},
            "message_snapshots": [{"message": {
                "type": 0,
                "content": "look",
                "flags": 0,
                "attachments": [{"filename": "clip.mp4", "size": 99, "url": "https://cdn/clip.mp4",
                    "content_type": "video/mp4", "proxy_url": "https://media/clip.mp4", "width": 640, "height": 360}],
                "embeds": [],
                "sticker_items": [{"id": "7", "name": "wave", "format_type": 1}],
            }}],
        }))
        .unwrap();
        assert!(message.forwarded && !message.editable);
        assert_eq!(message.content, "look");
        assert_eq!(
            message.attachments[0].video_url.as_deref(),
            Some("https://cdn/clip.mp4")
        );
        assert_eq!(message.attachments[1].shown, Shown::Sticker);

        let reply = parse(&json!({
            "id": "1", "type": 19, "content": "mine", "author": {"id": "1"},
            "message_reference": {"type": 0, "message_id": "9"},
            "referenced_message": {"id": "9", "author": {"id": "2"}, "content": "theirs"},
        }))
        .unwrap();
        assert!(!reply.forwarded);
        assert_eq!(reply.content, "mine");
    }

    #[test]
    fn tells_who_used_which_command_an_apps_answer_answers() {
        let answer = |kind: u64, extra: Value| {
            let mut value = json!({"id": "900", "type": kind, "channel_id": "11",
                "author": {"id": "5", "username": "app", "bot": true}, "content": "Done"});
            value
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            parse(&value).unwrap()
        };
        let alice = json!({"id": "1", "username": "alice", "global_name": "Alice"});
        let slash = answer(
            20,
            json!({"interaction_metadata": {"id": "901", "type": 2,
            "name": "config set", "command_type": 1, "user": alice,
            "authorizing_integration_owners": {"0": "10"}}}),
        );
        let interaction = slash.interaction.unwrap();
        assert_eq!(
            (
                interaction.user_id.as_str(),
                interaction.user.as_str(),
                interaction.name.as_deref(),
                interaction.command_type
            ),
            ("1", "Alice", Some("config set"), Some(CHAT_INPUT))
        );
        assert!(slash.reply.is_none());
        let old = answer(
            20,
            json!({"interaction": {"id": "902", "type": 2, "name": "ping",
            "user": {"id": "1", "username": "alice"}}}),
        );
        let interaction = old.interaction.unwrap();
        assert_eq!(
            (interaction.id.as_str(), interaction.user.as_str()),
            ("902", "alice")
        );
        assert_eq!(interaction.name.as_deref(), Some("ping"));
        let user = answer(
            23,
            json!({"interaction_metadata": {"id": "903", "type": 2,
            "name": "High five", "command_type": 2, "user": alice,
            "target_user": {"id": "2", "username": "bob", "global_name": "Bob"}}}),
        );
        let interaction = user.interaction.unwrap();
        assert_eq!(interaction.command_type, Some(USER_COMMAND));
        assert_eq!(
            interaction.target_user,
            Some(("2".to_owned(), "Bob".to_owned()))
        );
        assert!(user.reply.is_none());
        let quote = answer(
            23,
            json!({"interaction_metadata": {"id": "904", "type": 2,
            "name": "Quote", "command_type": 3, "user": alice, "target_message_id": "500"},
            "message_reference": {"message_id": "500", "channel_id": "11"},
            "referenced_message": {"id": "500", "author": {"id": "2", "username": "bob"},
                "content": "Wise words"}}),
        );
        assert_eq!(
            quote.interaction.unwrap().target_message_id.as_deref(),
            Some("500")
        );
        assert!(matches!(quote.reply, Some(Reply::Message { id, .. }) if id == "500"));
        let button = |id: &str| {
            answer(
                0,
                json!({"id": id, "interaction_metadata": {"id": "905", "type": 3,
                "user": alice, "interacted_message_id": "600"}}),
            )
        };
        let follow_up = button("900");
        assert!(matches!(&follow_up.reply, Some(Reply::Unknown { id }) if id == "600"));
        assert_eq!(follow_up.interaction.unwrap().name, None);
        assert!(button("600").reply.is_none());
        let form = answer(
            20,
            json!({"interaction_metadata": {"id": "906", "type": 5,
            "user": alice,
            "triggering_interaction_metadata": {"id": "907", "type": 2, "name": "feedback",
                "command_type": 1, "user": alice}}}),
        );
        let interaction = form.interaction.unwrap();
        assert_eq!(
            (interaction.id.as_str(), interaction.name.as_deref()),
            ("906", Some("feedback"))
        );
        let form = answer(
            0,
            json!({"interaction_metadata": {"id": "908", "type": 5,
            "user": alice,
            "triggering_interaction_metadata": {"id": "909", "type": 3, "user": alice,
                "interacted_message_id": "600"}}}),
        );
        assert_eq!(form.interaction.unwrap().name, None);
        assert!(matches!(&form.reply, Some(Reply::Unknown { id }) if id == "600"));
    }

    #[test]
    fn tells_an_answer_only_this_account_sees_and_one_still_to_come() {
        let answer = |flags: u64| {
            parse(&json!({
                "id": "5", "channel_id": "2", "type": 20, "content": "", "flags": flags,
                "author": {"id": "9", "username": "Status Bot", "bot": true},
                "interaction_metadata": {"id": "7", "type": 2, "user": {"id": "1"}},
            }))
            .unwrap()
        };
        let thinking = answer(EPHEMERAL | LOADING);
        assert!(thinking.ephemeral && thinking.loading);
        let answered = answer(EPHEMERAL);
        assert!(answered.ephemeral && !answered.loading);
        let public = answer(LOADING);
        assert!(!public.ephemeral && public.loading);
        let plain = answer(0);
        assert!(!plain.ephemeral && !plain.loading);
    }

    #[test]
    fn reads_a_voice_messages_length_and_waveform() {
        let voice = |flags: u64, recording: Value| {
            parse(&json!({
                "id": "1", "type": 0, "content": "", "author": {"id": "2"}, "flags": flags,
                "attachments": [recording],
            }))
            .unwrap()
            .voice
        };
        let recording = json!({
            "filename": "voice-message.ogg", "size": 36000, "url": "https://cdn/v.ogg",
            "content_type": "audio/ogg", "duration_secs": 5.48, "waveform": "AAh/gP8=",
        });
        assert_eq!(
            voice(1 << 13, recording.clone()),
            Some(VoiceMessage {
                duration_ms: 5480,
                waveform: [0, 8, 127, 128, 255].into(),
            })
        );
        assert_eq!(voice(0, recording), None);
        let long = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, [9; 300]);
        let odd = voice(
            1 << 13,
            json!({"filename": "a.ogg", "url": "https://cdn/a.ogg", "waveform": "!", "duration_secs": 1}),
        )
        .unwrap();
        assert_eq!((odd.duration_ms, odd.waveform.len()), (1000, 0));
        let cut = voice(
            1 << 13,
            json!({"filename": "a.ogg", "url": "https://cdn/a.ogg", "waveform": long}),
        )
        .unwrap();
        assert_eq!((cut.duration_ms, cut.waveform.len()), (0, 256));
    }

    #[test]
    fn forwards_what_discord_forwards() {
        let forwardable = |extra: Value| {
            let mut value = json!({"id": "1", "type": 0, "content": "hi", "author": {"id": "1"}});
            value
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            parse(&value).unwrap().forwardable
        };
        assert!(forwardable(json!({})));
        assert!(forwardable(json!({"type": 19, "referenced_message": null})));
        assert!(forwardable(
            json!({"flags": (1 << 14) | (1 << 13) | (1 << 12)})
        ));
        assert!(!forwardable(json!({"flags": 1 << 6})));
        assert!(!forwardable(json!({"poll": {"question": {"text": "?"}}})));
        assert!(!forwardable(json!({"type": 6})));
    }

    #[test]
    fn reads_a_poll_and_counts_votes_on_it() {
        let mut message = parse(&json!({
            "id": "1", "type": 0, "content": "", "author": {"id": "2"},
            "poll": {
                "question": {"text": "Lunch?"},
                "answers": [
                    {"answer_id": 1, "poll_media": {"text": "Pizza", "emoji": {"id": null, "name": "🍕"}}},
                    {"answer_id": 2, "poll_media": {"text": "Soup", "emoji": {"id": "77", "name": ""}}},
                    {"answer_id": 3, "poll_media": {"text": "Salad"}},
                ],
                "expiry": "2026-10-20T12:00:00.000000+00:00",
                "allow_multiselect": true,
                "layout_type": 1,
                "results": {"is_finalized": false, "answer_counts": [
                    {"id": 1, "count": 3, "me_voted": true},
                    {"id": 3, "count": 1, "me_voted": false},
                ]},
            },
        }))
        .unwrap();
        assert!(!message.editable, "a poll stays as it was sent");
        let poll = message.poll.as_ref().unwrap();
        assert_eq!(poll.question, "Lunch?");
        assert!(poll.multiselect && poll.counted && !poll.finalized);
        let expiry = iso_ms("2026-10-20T12:00:00Z").unwrap();
        assert_eq!(poll.expiry, Some(expiry));
        assert!(!poll.closed(expiry - 1));
        assert!(poll.closed(expiry));
        let answers: Vec<_> = poll
            .answers
            .iter()
            .map(|answer| {
                (
                    answer.id,
                    answer.text.as_str(),
                    answer.emoji.clone(),
                    answer.votes,
                    answer.me,
                )
            })
            .collect();
        assert_eq!(
            answers,
            [
                (1, "Pizza", Some(("🍕".to_owned(), None)), 3, true),
                (
                    2,
                    "Soup",
                    Some((":77:".to_owned(), Some("77".to_owned()))),
                    0,
                    false
                ),
                (3, "Salad", None, 1, false),
            ]
        );
        message.vote(2, false, true);
        message.vote(1, true, false);
        message.vote(9, false, true);
        let poll = message.poll.as_ref().unwrap();
        assert_eq!((poll.answers[0].votes, poll.answers[0].me), (2, false));
        assert_eq!(poll.answers[1].votes, 1);
    }

    #[test]
    fn keeps_a_closed_polls_winner_for_its_card() {
        let field = |name: &str, value: &str| json!({"name": name, "value": value});
        let value = json!({
            "message_reference": {"message_id": "7"},
            "embeds": [{"fields": [
                field("poll_question_text", "Lunch?"),
                field("victor_answer_id", "1"),
                field("victor_answer_text", "Pizza"),
                field("victor_answer_votes", "3"),
                field("total_votes", "5"),
            ]}],
        });
        let outcome = super::poll_outcome(&value);
        assert_eq!(outcome.question, "Lunch?");
        assert_eq!(outcome.message.as_deref(), Some("7"));
        assert_eq!(outcome.winner, Some(("Pizza".to_owned(), 60)));
    }

    #[test]
    fn tells_a_tied_poll_from_one_nobody_voted_in() {
        let field = |name: &str, value: &str| json!({"name": name, "value": value});
        let outcome = |votes: &str, total: &str| {
            super::poll_outcome(&json!({"embeds": [{"fields": [
                field("victor_answer_votes", votes),
                field("total_votes", total),
            ]}]}))
        };
        let tied = outcome("2", "4");
        assert_eq!((tied.winner, tied.tie, tied.unvoted), (None, Some(50), false));
        let silent = outcome("0", "0");
        assert_eq!((silent.winner, silent.tie, silent.unvoted), (None, None, true));
    }

    #[test]
    fn tells_of_a_closed_poll_and_its_winner() {
        let notice = |fields: Value| {
            parse(&json!({
                "id": "5", "type": 46, "content": "", "author": {"id": "2"},
                "message_reference": {"message_id": "1"},
                "embeds": [{"type": "poll_result", "fields": fields}],
            }))
            .unwrap()
            .system
            .unwrap()
        };
        let field =
            |name: &str, value: &str| json!({"name": name, "value": value, "inline": false});
        assert_eq!(
            notice(json!([
                field("poll_question_text", "Lunch?"),
                field("victor_answer_votes", "3"),
                field("total_votes", "4"),
                field("victor_answer_id", "1"),
                field("victor_answer_text", "Pizza"),
                field("victor_answer_emoji_name", "🍕"),
            ])),
            "'s poll \u{201c}Lunch?\u{201d} has closed. Winning answer: 🍕 Pizza, 3 votes (75%)."
        );
        assert_eq!(
            notice(json!([
                field("poll_question_text", "Lunch?"),
                field("total_votes", "0")
            ])),
            "'s poll \u{201c}Lunch?\u{201d} has closed. There was no winner."
        );
    }

    #[test]
    fn a_member_who_rejoined_has_no_join_time_to_be_new_by() {
        let mut names = Names::default();
        let member = |user: &str, flags: u64| {
            json!({"user": {"id": user, "username": user},
                   "joined_at": "2026-11-18T12:00:00.000000+00:00", "flags": flags})
        };
        names.learn_member("10", &member("1", 0));
        names.learn_member("10", &member("2", 1));
        assert!(names.joined_at("10", "1").is_some());
        assert_eq!(names.joined_at("10", "2"), None, "DID_REJOIN");
    }

    #[test]
    fn learns_the_author_a_reply_quotes() {
        let mut names = Names::default();
        names.learn_message(
            None,
            &json!({
                "id": "1", "type": 19, "author": {"id": "1", "username": "me"},
                "referenced_message": {
                    "id": "9", "author": {"id": "2", "username": "ann", "avatar": "abc"},
                    "content": "hello",
                },
            }),
        );
        assert!(
            names
                .avatar(None, "2")
                .ends_with("/avatars/2/abc.webp?size=128")
        );
    }

    #[test]
    fn someone_new_posting_keeps_the_names_version() {
        let mut names = Names::default();
        let post = |nick: Option<&str>| {
            json!({
                "author": {"id": "7", "username": "ann", "global_name": "Ann", "avatar": "a"},
                "member": {"roles": ["30"], "nick": nick},
                "mentions": [{"id": "8", "username": "bo", "member": {"roles": ["31"]}}],
            })
        };
        names.learn_message(Some("10"), &post(None));
        assert_eq!(names.version(), 0);
        assert_eq!(names.roles("10", "7"), ["30"]);
        assert_eq!(names.roles("10", "8"), ["31"]);
        names.learn_message(Some("10"), &post(None));
        assert_eq!(names.version(), 0);
        names.learn_message(Some("10"), &post(Some("Annie")));
        assert_eq!(names.version(), 1);
        assert_eq!(names.name("10", "7"), Some("Annie"));
    }

    #[test]
    fn a_server_nickname_wins_over_a_friend_nickname_only_in_that_server() {
        let mut names = Names::default();
        names.learn_user(&json!({"id": "2", "username": "ann", "global_name": "Ann"}));
        names.learn_member("10", &json!({"user_id": "2", "nick": "Annie"}));
        names.set_friend_nickname("2", Some("Bestie".into()));
        assert_eq!(names.name("10", "2"), Some("Annie"));
        assert_eq!(names.name("20", "2"), Some("Bestie"));
        assert_eq!(names.name("@me", "2"), Some("Bestie"));
    }

    #[test]
    fn prefers_server_avatars() {
        let mut names = Names::default();
        names.learn_user(&json!({"id": "2", "username": "ann", "avatar": "abc"}));
        names.learn_member("10", &json!({"user_id": "2", "avatar": "def"}));
        assert!(
            names
                .avatar(None, "2")
                .ends_with("/avatars/2/abc.webp?size=128")
        );
        assert!(
            names
                .avatar(Some("10"), "2")
                .ends_with("/guilds/10/users/2/avatars/def.webp?size=128")
        );
        assert!(
            names
                .avatar(Some("11"), "2")
                .ends_with("/avatars/2/abc.webp?size=128")
        );
        names.learn_user(&json!({"id": "2", "username": "ann"}));
        assert!(names.avatar(None, "2").contains("/avatars/2/"));
        names.learn_user(&json!({"id": "2", "username": "ann", "avatar": null}));
        assert!(names.avatar(None, "2").contains("/embed/avatars/"));
    }

    #[test]
    fn reads_iso_times() {
        assert_eq!(iso_ms("2026-10-06T14:05:00+00:00"), Some(1_791_295_500_000));
        assert_eq!(iso_ms("2026-10-06T14:05:00.25Z"), Some(1_791_295_500_250));
        assert_eq!(
            iso_ms("2026-10-06T16:05:00.000000+02:00"),
            Some(1_791_295_500_000)
        );
        assert_eq!(iso_ms("soon"), None);
        assert_eq!(
            snowflake_ms(&snowflake_at(1_791_295_500_000).to_string()),
            1_791_295_500_000
        );
    }

    #[test]
    fn renders_mentions_emoji_and_times() {
        let mut names = Names::default();
        names.learn_message(
            Some("10"),
            &json!({
                "author": {"id": "1", "username": "me"},
                "mentions": [{"id": "2", "username": "ann", "global_name": "Ann", "member": {"nick": "Annie"}}],
            }),
        );
        let server = Server {
            id: "10".into(),
            role_names: HashMap::from([("30".into(), "Mods".into())]).into(),
            text_channels: vec![ready::Channel {
                id: "11".into(),
                name: "general".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            names.render(
                Some(&server),
                "<@2> <@!1> <@&30> in <#11> <:pog:5> <a:dance:6> <t:1791295500:t> <@9> a < b"
            ),
            format!(
                "@Annie @me @Mods in #general :pog: :dance: {} @Discord user a < b",
                local(1_791_295_500).format("%H:%M")
            )
        );
        assert_eq!(
            custom_emoji("<:pog:5> <a:dance:6> <:pog:5> <@2> <:bad:x> `<:x:>`"),
            [
                CustomEmoji {
                    name: "pog".into(),
                    id: "5".into(),
                    animated: false
                },
                CustomEmoji {
                    name: "dance".into(),
                    id: "6".into(),
                    animated: true
                },
            ]
        );
        assert!(names.knows_member("10", "2") && !names.knows_member("10", "1"));
        let mention = |text: &str, target, at: &[usize]| Mention {
            text: text.into(),
            target,
            at: at.to_vec(),
        };
        assert_eq!(
            names.render_mentions(Some(&server), "<@2> and <@!2>, <@&30>, <#11> <@x"),
            (
                "@Annie and @Annie, @Mods, #general <@x".to_owned(),
                vec![
                    mention("@Annie", MentionTarget::User("2".into()), &[0, 11]),
                    mention("@Mods", MentionTarget::Role("30".into()), &[19]),
                    mention("#general", MentionTarget::Channel("11".into()), &[26])
                ]
            )
        );
        assert_eq!(
            names.render_mentions(Some(&server), "<#99>"),
            ("#channel".to_owned(), vec![])
        );
        assert_eq!(
            names.render_mentions(None, "<#11>"),
            ("#channel".to_owned(), vec![])
        );
        assert_eq!(
            names.render_mentions(
                Some(&server),
                "@here <@2>@everyone x@everyones \\@here @heresy"
            ),
            (
                "@here @Annie@everyone x@everyones \\@here @heresy".to_owned(),
                vec![
                    mention("@here", MentionTarget::Everyone, &[0, 41]),
                    mention("@Annie", MentionTarget::User("2".into()), &[6]),
                    mention("@everyone", MentionTarget::Everyone, &[12, 23]),
                ]
            )
        );
        names.learn_member("10", &json!({"user_id": "2", "roles": ["30"]}));
        names.learn_member("10", &json!({"user_id": "3", "roles": ["31"]}));
        assert_eq!(names.members_with_role("10", "30"), ["2"]);
    }

    #[test]
    fn the_version_changes_only_with_what_names_show() {
        let mut names = Names::default();
        let ann = json!({"id": "2", "username": "ann", "avatar": "abc"});
        names.learn_user(&ann);
        let learned = names.version();
        assert_eq!(learned, 0, "someone new changes nothing shown");
        names.learn_user(&ann);
        names.learn_member("10", &json!({"user": ann, "nick": null, "roles": []}));
        let member = names.version();
        assert!(
            member > learned,
            "a server profile, though without a nickname"
        );
        names.learn_member("10", &json!({"user": ann, "nick": null, "roles": []}));
        assert_eq!(names.version(), member, "the same again");
        names.learn_member("10", &json!({"user_id": "2", "nick": "Annie", "roles": []}));
        assert!(names.version() > member, "a nickname");
    }

    #[test]
    fn learns_decorations_nameplates_and_styles_and_keeps_them_over_partial_users() {
        let mut names = Names::default();
        let ann = json!({
            "id": "2", "username": "ann",
            "avatar_decoration_data": {"asset": "a_x", "sku_id": "77", "expires_at": null},
            "collectibles": {"nameplate": {"sku_id": "88", "asset": "nameplates/x/",
                                           "label": "X", "palette": "teal"}},
            "display_name_styles": {"font_id": 3, "effect_id": 2, "colors": [16711680, 255]},
        });
        names.learn_user(&ann);
        assert!(
            names
                .decoration(None, "2")
                .unwrap()
                .ends_with("/collectibles-shop/77/static")
        );
        let plate = names.nameplate(None, "2").unwrap();
        assert_eq!(plate.colors, Some([0x086460, 0x7deed7]));
        assert!(plate.picture.ends_with("/collectibles-shop/88/static"));
        let style = names.style(None, "2").unwrap();
        assert_eq!((style.font, style.effect), (3, 2));
        assert_eq!(style.colors(), [0xff0000, 0x0000ff]);
        assert_eq!(names.decoration(None, "3"), None);
        names.learn_user(&json!({"id": "2", "username": "ann"}));
        assert!(names.decoration(None, "2").is_some() && names.nameplate(None, "2").is_some());
        assert!(names.style(None, "2").is_some());
        let saved = serde_json::to_string(&names.saving()).unwrap();
        let restored = Names::restore(serde_json::from_str(&saved).unwrap());
        assert_eq!(restored.decoration(None, "2"), names.decoration(None, "2"));
        assert_eq!(restored.nameplate(None, "2"), names.nameplate(None, "2"));
        assert_eq!(restored.style(None, "2"), names.style(None, "2"));
        names.learn_user(
            &json!({"id": "2", "username": "ann", "avatar_decoration_data": null,
            "collectibles": {}, "display_name_styles": null}),
        );
        assert_eq!(names.decoration(None, "2"), None);
        assert_eq!(names.nameplate(None, "2"), None);
        assert_eq!(names.style(None, "2"), None);
    }

    #[test]
    fn what_a_member_equips_for_a_server_wins_there_alone() {
        let mut names = Names::default();
        names.learn_user(&json!({"id": "2", "username": "ann",
            "avatar_decoration_data": {"asset": "a", "sku_id": "77"},
            "display_name_styles": {"font_id": 11, "effect_id": 1, "colors": [1]}}));
        names.learn_member(
            "10",
            &json!({"user": {"id": "2", "username": "ann"}, "roles": [],
            "avatar_decoration_data": {"asset": "b", "sku_id": "78"},
            "collectibles": {"nameplate": {"sku_id": "90", "palette": "sky"}},
            "display_name_styles": {"font_id": 4, "effect_id": 3, "colors": [2]}}),
        );
        let ends = |url: Option<Arc<str>>, sku: &str| {
            url.is_some_and(|url| url.ends_with(&format!("/collectibles-shop/{sku}/static")))
        };
        assert!(
            ends(names.decoration(Some("10"), "2"), "78"),
            "the server's"
        );
        assert!(
            ends(names.decoration(Some("11"), "2"), "77"),
            "elsewhere, their own"
        );
        assert!(ends(names.decoration(None, "2"), "77"));
        assert_eq!(
            names.nameplate(Some("10"), "2").unwrap().colors,
            Some([0x0080b7, 0x56ccff])
        );
        assert_eq!(names.nameplate(Some("11"), "2"), None);
        assert_eq!(names.style(Some("10"), "2").unwrap().font, 4);
        assert_eq!(names.style(None, "2").unwrap().font, 11);
        names.learn_member("10", &json!({"user_id": "2", "roles": []}));
        assert!(ends(names.decoration(Some("10"), "2"), "78"));
        let saved = serde_json::to_string(&names.saving()).unwrap();
        let restored = Names::restore(serde_json::from_str(&saved).unwrap());
        assert!(ends(restored.decoration(Some("10"), "2"), "78"));
        assert_eq!(
            restored.style(Some("10"), "2"),
            names.style(Some("10"), "2")
        );
        names.learn_member(
            "10",
            &json!({"user_id": "2", "roles": [],
            "avatar_decoration_data": null, "display_name_styles": null}),
        );
        assert!(ends(names.decoration(Some("10"), "2"), "77"));
        assert_eq!(names.style(Some("10"), "2").unwrap().font, 11);
        names.forget_member("10", "2");
        assert_eq!(names.nameplate(Some("10"), "2"), None);
    }

    #[test]
    fn forgets_those_learned_longest_ago_once_there_are_too_many() {
        let mut names = Names::default();
        let person = |n: usize| json!({"id": n.to_string(), "username": format!("p{n}")});
        names.learn_member(
            "10",
            &json!({"user": person(0), "nick": "Zero", "roles": []}),
        );
        names.learn_user(&person(1));
        for n in 2..=KEPT_PEOPLE {
            names.learn_user(&person(n));
            if n == KEPT_PEOPLE / 2 {
                assert_eq!(names.name("10", "0"), Some("Zero"));
            }
        }
        let version = names.version();
        names.learn_user(&person(KEPT_PEOPLE + 1));
        assert_eq!(names.version(), version, "what was shown with them stays");
        assert!(names.seen.len() <= KEPT_PEOPLE * 3 / 4 + 1);
        assert_eq!(names.user_name("1"), None, "learned first");
        assert_eq!(names.name("10", "0"), Some("Zero"));
        assert!(names.knows_member("10", "0"));
        assert!(names.user_name(&KEPT_PEOPLE.to_string()).is_some());
        let saved = serde_json::to_vec(&names.saving()).unwrap();
        let restored = Names::restore(serde_json::from_slice(&saved).unwrap());
        assert_eq!(restored.users.len(), names.users.len());
    }

    #[test]
    fn knows_bots_from_any_full_user_object_and_keeps_them() {
        let mut names = Names::default();
        names.learn_user(&json!({"id": "2", "username": "helper", "bot": true}));
        names.learn_user(&json!({"id": "4", "bot": true, "public_flags": 1 << 16}));
        names.learn_user(&json!({"id": "4", "username": "partial"}));
        let saved = serde_json::to_vec(&names.saving()).unwrap();
        let kept = Names::restore(serde_json::from_slice(&saved).unwrap());
        assert!(kept.has_verified_app("4"));
        assert!(!kept.has_verified_app("2"));
        names.learn_user(&json!({"id": "3", "username": "ann"}));
        names.learn_member("10", &json!({"user": {"id": "2"}, "roles": []}));
        assert!(names.is_bot("2"));
        assert!(!names.is_bot("3"));
        let saved = serde_json::to_vec(&names.saving()).unwrap();
        let restored = Names::restore(serde_json::from_slice(&saved).unwrap());
        assert!(restored.is_bot("2"));
        names.learn_user(&json!({"id": "2", "username": "helper", "bot": false}));
        assert!(!names.is_bot("2"));
    }

    #[test]
    fn learns_server_tags_and_keeps_them_across_partial_objects() {
        let mut names = Names::default();
        let wears = |enabled: bool| {
            json!({"id": "2", "username": "ann", "primary_guild": {
                "identity_guild_id": "10", "identity_enabled": enabled,
                "tag": "CODE", "badge": "abc123"}})
        };
        names.learn_user(&wears(true));
        let tag = names.server_tag("2").unwrap();
        assert_eq!(&*tag.text, "CODE");
        assert_eq!(tag.guild, NonZeroU64::new(10), "its card opens its server");
        assert!(
            tag.badge
                .as_deref()
                .unwrap()
                .ends_with("/clan-badges/10/abc123.png?size=32")
        );
        assert_eq!(names.server_tag("3"), None);

        names.learn_user(&json!({"id": "2"}));
        assert!(names.server_tag("2").is_some());

        let saved = serde_json::to_vec(&names.saving()).unwrap();
        let restored = Names::restore(serde_json::from_slice(&saved).unwrap());
        assert_eq!(restored.server_tag("2"), names.server_tag("2"));
        let earlier = json!({
            "users": [], "nicknames": [], "members": [], "avatars": [],
            "member_avatars": [], "roles": [], "tags": [["2", "CODE", null]]});
        let mut restored = Names::restore(serde_json::from_value(earlier).unwrap());
        let old = restored.server_tag("2").expect("an older saved tag");
        assert_eq!((&*old.text, old.guild), ("CODE", None));
        restored.learn_user(&wears(true));
        assert_eq!(restored.server_tag("2"), names.server_tag("2"));

        let version = names.version();
        names.learn_user(&wears(false));
        assert_eq!(names.server_tag("2"), None);
        assert!(names.version() > version);
        names.learn_user(&wears(true));
        names.learn_user(&json!({"id": "2", "primary_guild": null}));
        assert_eq!(names.server_tag("2"), None);

        names.learn_user(&wears(true));
        names.learn_user(&json!({"id": "2", "primary_guild": {
            "identity_guild_id": "10", "identity_enabled": null, "tag": "OLD"}}));
        assert_eq!(names.server_tag("2"), None);

        names.learn_user(&json!({"id": "2", "primary_guild": {
            "identity_guild_id": "10", "identity_enabled": true, "tag": "AB", "badge": null}}));
        assert_eq!(names.server_tag("2").unwrap().badge, None);
        names.learn_user(&json!({"id": "2", "primary_guild": {
            "identity_guild_id": "10", "identity_enabled": true, "tag": " "}}));
        assert_eq!(names.server_tag("2"), None);
    }

    #[test]
    fn learns_roles_for_name_colours() {
        let mut names = Names::default();
        names.learn_member("10", &json!({"user_id": "2", "roles": ["30", "31"]}));
        let server = Server {
            id: "10".into(),
            role_colors: HashMap::from([
                ("30".into(), (1, 0x3498db)),
                ("31".into(), (2, 0xe91e63)),
            ])
            .into(),
            ..Default::default()
        };
        assert_eq!(
            server.color(names.roles("10", "2")),
            Some(0xe91e63),
            "the highest role's"
        );
        names.learn_member("10", &json!({"user_id": "2", "nick": "Annie"}));
        assert_eq!(
            names.roles("10", "2"),
            ["30", "31"],
            "kept when a member object leaves them out"
        );
        assert!(names.roles("11", "2").is_empty());
    }

    #[test]
    fn mentions_call_on_this_account_as_discord_highlights_them() {
        let me = "1";
        let message = |extra: Value| {
            let mut value = json!({"id": "500", "channel_id": "11", "type": 0,
                "author": {"id": "2", "username": "bob"}, "content": "hi"});
            value
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            parse(&value).unwrap()
        };
        let server = ServerMarks {
            roles: vec!["30".into()],
            ..Default::default()
        };
        let pings = |extra: Value| message(extra).mentions_me(me, Some(&server));
        assert!(!pings(json!({})));
        assert!(pings(
            json!({"mentions": [{"id": "1", "username": "alice"}]})
        ));
        assert!(!pings(
            json!({"mentions": [{"id": "3", "username": "carol"}]})
        ));
        assert!(pings(json!({"mention_roles": ["30"]})), "Alice's role");
        assert!(!pings(json!({"mention_roles": ["31"]})));
        assert!(pings(json!({"mention_everyone": true})));
        let reply = |author: &str| {
            json!({"type": 19, "referenced_message": {"id": "400",
                "author": {"id": author, "username": "someone"}, "content": "plan"}})
        };
        assert!(pings(reply("1")), "a reply to Alice, pinging her or not");
        assert!(!pings(reply("3")));
        let names = |extra: Value| message(extra).names_me(me, Some(&server));
        let ping = |content: &str| {
            let mut value = reply("1");
            value["mentions"] = json!([{"id": "1", "username": "alice"}]);
            value["content"] = json!(content);
            value
        };
        assert!(!names(reply("1")));
        assert!(names(ping("sure")), "a ping reply");
        assert!(names(ping("sure <@1>")));
        assert!(names(ping("sure <@!1>")));
        assert!(names(
            json!({"mentions": [{"id": "1", "username": "alice"}]})
        ));
        assert!(message(ping("sure")).replies_to(me));
        assert!(!message(reply("3")).replies_to(me));

        let quiet = ServerMarks {
            suppress_everyone: true,
            suppress_roles: true,
            ..server.clone()
        };
        let quieted = |extra: Value| message(extra).mentions_me(me, Some(&quiet));
        assert!(!quieted(json!({"mention_everyone": true})));
        assert!(!quieted(json!({"mention_roles": ["30"]})));
        assert!(quieted(
            json!({"mentions": [{"id": "1", "username": "alice"}]})
        ));
        let own = message(json!({"author": {"id": "1", "username": "alice"},
            "mention_everyone": true}));
        assert!(!own.mentions_me(me, Some(&server)));
        assert!(!message(json!({"mention_everyone": true})).mentions_me(me, None));
    }
    #[test]
    fn discords_own_account_is_official_until_a_user_says_otherwise() {
        assert!(is_official(&json!({"id": "1", "system": true})));
        assert!(is_official(&json!({"id": "1", "public_flags": 1 << 12})));
        assert!(!is_official(&json!({"id": "1", "public_flags": 64})));
        assert!(is_verified_app(&json!({"id": "1", "public_flags": 1 << 16})));
        assert!(!is_verified_app(&json!({"id": "1", "public_flags": 1 << 12})));
        let mut names = Names::default();
        names.learn_user(&json!({"id": "1", "username": "Discord", "system": true}));
        assert!(names.is_official("1"));
        names.learn_user(&json!({"id": "1"}));
        assert!(names.is_official("1"));
        names.learn_user(&json!({"id": "1", "public_flags": 0}));
        assert!(!names.is_official("1"));
        assert!(!names.is_official("2"));
    }

    #[test]
    fn timestamps_in_plain_text_become_times() {
        let at = 1_791_295_500;
        let time = timestamp(at, Some("t"));
        assert_eq!(
            render_timestamps(&format!("My 12AM is your <t:{at}:t>!")),
            format!("My 12AM is your {time}!")
        );
        assert_eq!(render_timestamps("<t:nope> and <t:1"), "<t:nope> and <t:1");
        for tag in [
            "<t:1:x>",
            "<t:1:R:x>",
            "<t:123456789012345678>",
            "<t:99999999999999999>",
            "<t:+1>",
        ] {
            assert_eq!(render_timestamps(tag), tag);
        }
        assert_ne!(render_timestamps("<t:-86400:d>"), "<t:-86400:d>");
    }

    #[test]
    fn timestamps_show_their_style() {
        let at = 1_791_295_500;
        let local = local(at);
        let day_first = TimestampFormat::DEFAULT;
        let month_first = TimestampFormat {
            twelve_hour: true,
            short_date: "%m/%d/%Y",
            long_date: "%B %-d, %Y",
        };
        let shown = |style, format| timestamp_at(at, style, at, format);
        let written = |pattern: &str| local.format(pattern).to_string();
        assert_eq!(shown(Some("t"), day_first), written("%H:%M"));
        assert_eq!(shown(Some("T"), day_first), written("%H:%M:%S"));
        assert_eq!(shown(Some("d"), day_first), written("%d/%m/%Y"));
        assert_eq!(shown(Some("D"), day_first), written("%-d %B %Y"));
        assert_eq!(shown(Some("f"), day_first), written("%-d %B %Y %H:%M"));
        assert_eq!(shown(None, day_first), shown(Some("f"), day_first));
        assert_eq!(shown(Some("F"), day_first), written("%A, %-d %B %Y %H:%M"));
        assert_eq!(shown(Some("s"), day_first), written("%d/%m/%Y %H:%M"));
        assert_eq!(shown(Some("S"), day_first), written("%d/%m/%Y %H:%M:%S"));
        assert_eq!(shown(Some("t"), month_first), written("%-I:%M %p"));
        assert_eq!(shown(Some("T"), month_first), written("%-I:%M:%S %p"));
        assert_eq!(shown(Some("d"), month_first), written("%m/%d/%Y"));
        assert_eq!(shown(Some("D"), month_first), written("%B %-d, %Y"));
        assert_eq!(
            shown(Some("f"), month_first),
            written("%B %-d, %Y %-I:%M %p")
        );
        assert_eq!(
            shown(Some("F"), month_first),
            written("%A, %B %-d, %Y %-I:%M %p")
        );
        assert_eq!(shown(Some("s"), month_first), written("%m/%d/%Y %-I:%M %p"));
    }

    #[test]
    fn relative_timestamps_use_discords_thresholds() {
        let at = 1_791_295_500;
        let ago =
            |seconds: i64| timestamp_at(at, Some("R"), at + seconds, TimestampFormat::DEFAULT);
        let (minute, hour, day) = (60, 3600, 86_400);
        assert_eq!(ago(10), "a few seconds ago");
        assert_eq!(ago(55), "a few seconds ago", "under a minute");
        assert_eq!(ago(-60), "in a minute");
        assert_eq!(ago(89), "a minute ago");
        assert_eq!(ago(5 * minute), "5 minutes ago");
        assert_eq!(ago(50 * minute), "50 minutes ago", "minutes count to 59");
        assert_eq!(ago(59 * minute), "59 minutes ago");
        assert_eq!(ago(60 * minute), "an hour ago");
        assert_eq!(ago(-3 * hour), "in 3 hours");
        assert_eq!(ago(21 * hour), "21 hours ago");
        assert_eq!(ago(22 * hour), "a day ago");
        assert_eq!(ago(10 * day), "10 days ago");
        assert_eq!(ago(25 * day), "25 days ago");
        assert_eq!(ago(26 * day), "a month ago");
        assert_eq!(ago(-90 * day), "in 3 months");
        assert_eq!(ago(320 * day), "a year ago");
        assert_eq!(ago(3 * 365 * day), "3 years ago");
    }
}
