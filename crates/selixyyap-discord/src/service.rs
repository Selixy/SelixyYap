use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, Mutex, RwLock},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use tokio::sync::{broadcast, mpsc, oneshot, watch};

use crate::{
    activity, activity_feed, afk,
    api::FileHead,
    api::{self, Api, PAGE, Span},
    cache, commands,
    display_settings::{self, Edit, Part},
    forum, gift, guild, interactions, invite, limits,
    marked::MarkedServer,
    member_list::{ListedMember, Presence},
    message::{self, Message, Names, Page, Reply},
    mfa,
    notifications::Change,
    oauth,
    profile::{self, Badge, Profile},
    profile_effect,
    ready::{self, PRIVATE, Server},
    scheduled_event, search, server_settings,
    settings::{self, CustomStatus},
    soundboard,
    stream::StreamServer,
    upload_progress::UploadProgress,
};

mod emails;
mod live;
mod marks;
mod member_lists;
mod member_search;
mod privacy;
mod publisher;
mod read_acks;
mod secret;
mod session;
mod stream_openings;
mod tracker;
mod voice_join;

pub use secret::Secret;

use member_lists::MemberLists;
use session::Shared;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Connecting,
    Online,
    Reconnecting,
    Offline(String),
    SignedOut,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceMember {
    pub user_id: String,
    pub name: String,
    pub avatar: String,
    pub muted: bool,
    pub deafened: bool,
    pub server_muted: bool,
    pub server_deafened: bool,
    pub streaming: bool,
    pub video: bool,
    pub elsewhere: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Account {
    pub name: String,
    #[serde(default)]
    pub username: String,
    pub avatar: String,
    #[serde(default)]
    pub decoration: Option<Arc<str>>,
    #[serde(default)]
    pub nameplate: Option<crate::collectibles::Nameplate>,
    pub premium_type: u8,
    #[serde(default)]
    pub mfa_enabled: bool,
    #[serde(default)]
    pub has_email: bool,
    #[serde(skip)]
    pub email: Option<Secret>,
    #[serde(skip)]
    pub phone: Option<Secret>,
    #[serde(default)]
    pub nsfw_allowed: bool,
    #[serde(default)]
    pub nsfw_commands_in_dms: bool,
    #[serde(default)]
    pub client_theme: Option<crate::client_theme::ClientTheme>,
    #[serde(default)]
    pub standard_theme: Option<crate::client_theme::Standard>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Conversation {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    #[serde(default)]
    pub decoration: Option<Arc<str>>,
    #[serde(default)]
    pub nameplate: Option<crate::collectibles::Nameplate>,
    #[serde(default)]
    pub style: Option<crate::collectibles::Style>,
    pub group: bool,
    #[serde(default)]
    pub tag: Option<crate::message::Tag>,
    #[serde(default)]
    pub official: bool,
    #[serde(default)]
    pub empty: bool,
    pub people: usize,
    #[serde(default)]
    pub owner: Option<String>,
    pub request: bool,
    pub spam: bool,
    pub person: Option<String>,
    pub unread: bool,
    pub mentions: u64,
    #[serde(default)]
    pub last_read: u64,
    #[serde(default)]
    pub muted: bool,
    pub call: bool,
    #[serde(skip)]
    pub ringing: Vec<VoiceMember>,
    #[serde(skip)]
    pub presence: Option<Presence>,
    #[serde(skip)]
    pub activity: Option<String>,
    #[serde(skip)]
    pub activities: crate::activity::Activities,
    #[serde(default)]
    pub preview: Option<Preview>,
    #[serde(default)]
    pub last_activity: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Preview {
    pub id: String,
    pub text: String,
    pub files: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FriendRequest {
    pub user_id: String,
    pub name: String,
    pub avatar: String,
    pub incoming: bool,
    pub spam: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BlockedUser {
    pub user_id: String,
    pub name: String,
    pub username: Option<String>,
    pub avatar: String,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Friend {
    pub user_id: String,
    pub name: String,
    pub username: Option<String>,
    pub avatar: String,
    #[serde(default)]
    pub decoration: Option<Arc<str>>,
    #[serde(default)]
    pub nickname: Option<String>,
    #[serde(default)]
    pub since: Option<u64>,
    #[serde(skip)]
    pub presence: Option<Presence>,
    #[serde(skip)]
    pub activity: Option<String>,
    #[serde(skip)]
    pub activities: crate::activity::Activities,
    #[serde(skip)]
    pub style: Option<crate::collectibles::Style>,
    #[serde(skip)]
    pub tag: Option<crate::message::Tag>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: String,
    pub name: String,
    pub avatar: String,
    pub friend: bool,
}

#[derive(Debug, Default)]
pub struct ThreadPage {
    pub threads: Vec<ready::Channel>,
    pub more: bool,
    pub starters: Starters,
}

pub type Starters = Vec<(String, Option<forum::Starter>)>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reactor {
    pub id: String,
    pub name: String,
    pub username: String,
    pub avatar: String,
    pub me: bool,
}

#[derive(Debug, Default)]
pub struct Found {
    pub total: u32,
    pub messages: Vec<Message>,
}

const SEARCH_PATIENCE: Duration = Duration::from_secs(30);

fn index_wait(answer: &Value, waited: &mut Duration) -> Option<Duration> {
    let wait = answer["retry_after"].as_f64().unwrap_or(1.0);
    let wait = crate::limits::sent_seconds(wait, Duration::from_millis(500), SEARCH_PATIENCE);
    *waited += wait;
    (*waited <= SEARCH_PATIENCE).then_some(wait)
}
const DEFAULT_ARCHIVE: u16 = 4320;
const INDEX_NOT_READY: u64 = 110000;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    #[serde(skip)]
    pub status: Status,
    pub user_id: Option<String>,
    pub account: Option<Account>,
    pub servers: Vec<MarkedServer>,
    #[serde(default)]
    pub folders: Vec<settings::Folder>,
    pub conversations: Vec<Arc<Conversation>>,
    pub friends: Arc<[String]>,
    #[serde(default)]
    pub friend_list: Arc<[Friend]>,
    pub blocked: Arc<[String]>,
    #[serde(default)]
    pub blocked_list: Arc<[BlockedUser]>,
    #[serde(default)]
    pub ignored: Arc<[String]>,
    pub presence: String,
    pub custom_status: Option<CustomStatus>,
    #[serde(default)]
    pub show_game: bool,
    #[serde(skip)]
    pub status_settings: Option<Arc<[u8]>>,
    #[serde(default)]
    pub display: crate::display_settings::Display,
    #[serde(skip)]
    pub appearance_settings: Option<Arc<[u8]>>,
    #[serde(skip)]
    pub text_settings: Option<Arc<[u8]>>,
    #[serde(default)]
    pub developer_mode: Option<bool>,
    #[serde(skip)]
    pub privacy: crate::privacy::Privacy,
    #[serde(skip)]
    pub playing: Option<Arc<crate::own_activity::Playing>>,
    #[serde(skip)]
    pub own_activities: crate::activity::Activities,
    #[serde(skip)]
    pub soundboard_volume: Option<f32>,
    #[serde(skip)]
    pub afk_timeout: Option<u64>,
    #[serde(skip)]
    pub join_sounds: Arc<[soundboard::JoinSound]>,
    #[serde(skip)]
    pub stream_previews_disabled: bool,
    pub friend_requests: Arc<[FriendRequest]>,
    #[serde(skip)]
    pub voice: HashMap<String, Vec<VoiceMember>>,
    #[serde(skip)]
    pub voice_started: Arc<HashMap<String, u64>>,
    #[serde(skip)]
    pub voice_places: Arc<HashMap<String, (Arc<str>, bool)>>,
    #[serde(skip)]
    pub listed: Option<(String, u64)>,
    #[serde(skip)]
    pub viewing: Vec<String>,
    #[serde(skip)]
    pub names: SharedNames,
}

#[derive(Clone, Default)]
pub struct SharedNames(Arc<RwLock<Names>>);

impl SharedNames {
    pub fn new(names: Arc<RwLock<Names>>) -> Self {
        Self(names)
    }

    pub fn read(&self) -> std::sync::RwLockReadGuard<'_, Names> {
        self.0
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl std::fmt::Debug for SharedNames {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SharedNames")
    }
}

#[derive(Clone, Debug)]
pub enum Live {
    InteractionCreated {
        nonce: String,
        id: String,
    },
    InteractionModal(Value),
    InteractionPage(Value),
    InteractionFailure {
        nonce: String,
        reason: u64,
    },
    InteractionSuccess {
        nonce: String,
    },
    AutocompleteChoices {
        nonce: String,
        choices: Value,
    },
    CommandIndexStale(commands::Stale),
    ActivityFeedStale {
        refresh_after_ms: Option<u64>,
    },
    Created(Message),
    Notify {
        guild: Option<String>,
        message: Message,
    },
    Updated(Message),
    Deleted {
        channel: String,
        id: String,
    },
    Reaction {
        channel: String,
        message: String,
        key: String,
        emoji: String,
        me: bool,
        added: bool,
    },
    Vote {
        channel: String,
        message: String,
        answer: u64,
        me: bool,
        added: bool,
    },
    ReactionsCleared {
        channel: String,
        message: String,
        key: Option<String>,
    },
    Typing {
        guild: Option<String>,
        channel: String,
        user: String,
        name: String,
    },
    Names,
    Members {
        channel: String,
        members: Vec<ListedMember>,
    },
    FavoriteGifs(Vec<crate::gifs::Favorite>),
    PlacesUsed(Vec<(String, crate::frecency::Uses)>),
    Emojis(crate::frecency::Emojis),
    StreamUpdated {
        stream_key: String,
        viewers: Vec<String>,
        paused: bool,
    },
    StreamEnded {
        stream_key: String,
        reason: Option<String>,
    },
    VoiceChannel {
        guild: String,
        channel: String,
    },
    VoiceElsewhere {
        guild: String,
    },
    VoiceMoved {
        guild: String,
        server: VoiceServer,
    },
    StreamMoved(StreamServer),
    MfaRequired {
        id: u64,
        methods: Vec<mfa::Method>,
    },
    ServerSettings {
        guild: String,
        settings: Box<server_settings::GuildSettings>,
    },
    ServerRole {
        guild: String,
        role: Box<server_settings::Role>,
    },
    ServerRoleDeleted {
        guild: String,
        role: String,
    },
    ServerBan {
        guild: String,
        ban: Box<server_settings::Ban>,
        banned: bool,
    },
    ServerStickers {
        guild: String,
        stickers: Vec<server_settings::GuildSticker>,
    },
    SoundboardSounds {
        guild: String,
        sounds: Vec<soundboard::Sound>,
    },
    SoundboardSound(soundboard::Sound),
    SoundboardSoundDeleted {
        guild: String,
        sound: String,
    },
    SoundPlayed(soundboard::Played),
    FavoriteSounds(Vec<String>),
}

#[derive(Clone)]
pub struct VoiceServer {
    pub user_id: String,
    pub session_id: String,
    pub token: String,
    pub endpoint: String,
}

impl std::fmt::Debug for VoiceServer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceServer")
            .field("user_id", &self.user_id)
            .field("session_id", &self.session_id)
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

enum Request {
    Reconnect,
    OpenThread {
        guild: String,
        id: String,
        thread: Option<Value>,
        beside: bool,
    },
    Beside {
        guild: String,
        thread: Option<String>,
    },
    Join {
        guild: String,
        channel: String,
        reply: oneshot::Sender<Result<VoiceServer>>,
    },
    Leave {
        guild: String,
    },
    SelfState {
        guild: String,
        channel: String,
        mute: bool,
        deaf: bool,
        video: bool,
    },
    View {
        guild: String,
        channel: Option<String>,
    },
    Members {
        guild: String,
        users: Vec<String>,
        reply: Option<oneshot::Sender<Vec<String>>>,
    },
    Search {
        guild: String,
        query: String,
        reply: oneshot::Sender<Vec<String>>,
    },
    MarkRead {
        guild: String,
        channel: String,
        sync: bool,
    },
    MarkUnread {
        channel: String,
        last: u64,
        mentions: u64,
        sync: bool,
    },
    GoLive {
        guild: String,
        channel: String,
        reply: oneshot::Sender<Result<StreamServer>>,
    },
    Watch {
        stream_key: String,
        reply: oneshot::Sender<Result<StreamServer>>,
    },
    EndStream {
        stream_key: String,
    },
    PauseStream {
        stream_key: String,
        paused: bool,
    },
    CustomStatus(Option<CustomStatus>),
    Status(String),
    ShowGame(bool),
    Display(crate::display_settings::Display),
    Inactive(Option<u64>, bool),
    Session(oneshot::Sender<Option<String>>),
    Soundboard {
        guilds: Vec<String>,
    },
    ServerList {
        list: settings::ServerList,
        reply: Option<oneshot::Sender<settings::ServerList>>,
    },
    Place {
        guild: String,
        placements: Vec<ready::Placement>,
        reply: Option<oneshot::Sender<Vec<ready::Placement>>>,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelSettings {
    pub name: String,
    pub topic: String,
    pub slowmode: u32,
    pub nsfw: bool,
}

impl ChannelSettings {
    fn of(channel: &Value) -> Self {
        Self {
            name: channel["name"].as_str().unwrap_or_default().to_owned(),
            topic: channel["topic"].as_str().unwrap_or_default().to_owned(),
            slowmode: channel["rate_limit_per_user"]
                .as_u64()
                .and_then(|seconds| u32::try_from(seconds).ok())
                .unwrap_or_default(),
            nsfw: channel["nsfw"].as_bool().unwrap_or(false),
        }
    }
}

#[derive(Default)]
struct FeedPlace {
    token: Option<String>,
    stale_after_ms: Option<u64>,
}

#[derive(Clone)]
pub struct Discord {
    requests: mpsc::UnboundedSender<Request>,
    snapshots: watch::Receiver<Arc<Snapshot>>,
    live: broadcast::Sender<Live>,
    api: Arc<Api>,
    names: Arc<RwLock<Names>>,
    profiles: Arc<Mutex<Vec<Kept>>>,
    tag_servers: Arc<Mutex<Vec<KeptServer>>>,
    feed_place: Arc<Mutex<FeedPlace>>,
    notes: Notes,
    effects: Arc<Mutex<Vec<Arc<profile_effect::Effect>>>>,
    frames: Frames,
    listed_threads: Arc<Mutex<HashMap<String, Value>>>,
    new_dms: Arc<Mutex<limits::Window>>,
    application_icons: Arc<Mutex<HashMap<String, Option<String>>>>,
    mfa: Arc<mfa::Prompts>,
    default_sounds: Arc<tokio::sync::Mutex<Option<Arc<[soundboard::Sound]>>>>,
    commands: commands::Kept,
    autocompletes: interactions::Autocompletes,
    status_writes: Arc<StatusWrites>,
    appearance_writes: Arc<StatusWrites>,
    text_writes: Arc<StatusWrites>,
}

#[derive(Default)]
struct StatusWrites {
    pending: std::sync::Mutex<PendingStatus>,
    sending: tokio::sync::Mutex<()>,
}

#[derive(Default)]
struct PendingStatus {
    status: Option<Vec<u8>>,
    seen: Option<Arc<[u8]>>,
    sent: Option<Vec<u8>>,
    writing: usize,
}

impl StatusWrites {
    fn lock(&self) -> std::sync::MutexGuard<'_, PendingStatus> {
        self.pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

const NEW_DMS: usize = 8;
const NEW_DM_SPAN: Duration = Duration::from_secs(10 * 60);

const EFFECTS: usize = 8;

struct Kept {
    user: String,
    guild: String,
    at: Instant,
    levels_asked: bool,
    member: (Option<String>, String),
    profile: Profile,
}

struct KeptServer {
    guild: String,
    at: Instant,
    profile: Option<guild::Profile>,
}

const LIVE_BACKLOG: usize = 256;
const PROFILE_AGE: Duration = Duration::from_secs(5 * 60);
const PROFILES: usize = 32;
const TAG_SERVER_AGE: Duration = Duration::from_secs(60);
const MISSING_ACCESS: u64 = 50001;

const NOTES: usize = 256;

type Notes = Arc<Mutex<HashMap<String, String>>>;

type Frames = Arc<Mutex<HashMap<String, Option<Arc<profile::Frame>>>>>;

fn keep_note(notes: &Notes, user: &str, note: &str) {
    let mut notes = notes
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if notes.len() >= NOTES && !notes.contains_key(user) {
        notes.clear();
    }
    notes.insert(user.to_owned(), note.to_owned());
}

impl Discord {
    pub fn start(token: String) -> Result<Self> {
        let api = Arc::new(Api::new(token.clone())?);
        if crate::client::test_server().is_none() {
            let api = api.clone();
            tokio::spawn(async move { api.preconnect().await });
        }
        let (requests, receiver) = mpsc::unbounded_channel();
        let key = crate::token::cache_key()
            .inspect_err(|error| tracing::warn!(%error, "Discord's files won't be kept"))
            .ok();
        let cache::Loaded {
            snapshot: cached,
            names,
            lists,
        } = cache::load(&token, key);
        let presence = settings::presence(
            if cached.presence.is_empty() {
                "online"
            } else {
                &cached.presence
            },
            cached.custom_status.as_ref(),
            now_ms(),
            settings::Away::default(),
        );
        let names = Arc::new(RwLock::new(names));
        let mut cached = cached;
        cached.names = SharedNames::new(names.clone());
        let (snapshots, watcher) = watch::channel(Arc::new(cached));
        let (live, _) = broadcast::channel(LIVE_BACKLOG);
        let notes = Notes::default();
        let (show_game, shown) = watch::channel(watcher.borrow().show_game);
        let activity = crate::own_activity::start(api.clone(), watcher.clone(), shown);
        let (spotify, accounts) = watch::channel(crate::spotify::Accounts::default());
        let music = crate::spotify::start(api.clone(), accounts);
        tokio::spawn(cache::keep(watcher.clone(), names.clone()));
        tokio::spawn(session::run(
            token,
            receiver,
            Shared {
                snapshots,
                live: live.clone(),
                names: names.clone(),
                notes: notes.clone(),
                api: api.clone(),
                lists: MemberLists::new(
                    lists,
                    live.clone(),
                    names.clone(),
                    Presence::parse(&presence),
                ),
                presence,
                activity,
                show_game,
                music,
                spotify,
                inactive: None,
                viewing: None,
                beside: None,
            },
        ));
        let kept_commands = commands::Kept::watching(live.subscribe());
        Ok(Self {
            requests,
            snapshots: watcher,
            live,
            api,
            names,
            profiles: Arc::default(),
            tag_servers: Arc::default(),
            feed_place: Arc::default(),
            notes,
            effects: Arc::default(),
            frames: Arc::default(),
            listed_threads: Arc::default(),
            new_dms: Arc::new(Mutex::new(limits::Window::new(NEW_DMS, NEW_DM_SPAN))),
            application_icons: Arc::default(),
            mfa: Arc::default(),
            default_sounds: Arc::default(),
            commands: kept_commands,
            autocompletes: interactions::Autocompletes::default(),
            status_writes: Arc::default(),
            appearance_writes: Arc::default(),
            text_writes: Arc::default(),
        })
    }

    pub fn snapshots(&self) -> watch::Receiver<Arc<Snapshot>> {
        self.snapshots.clone()
    }

    pub fn live(&self) -> broadcast::Receiver<Live> {
        self.live.subscribe()
    }

    pub async fn command_index(
        &self,
        guild: Option<&str>,
        channel: &str,
    ) -> Result<Arc<commands::CommandIndex>> {
        let fetch = |resource: String| async move { self.api.command_index(&resource).await };
        let place = match guild {
            Some(guild) => {
                let owner = commands::Owner::Guild(guild.to_owned());
                Some(self.commands.get(owner, None, fetch).await?)
            }
            None => match self.dm_bot(channel) {
                Some(bot) => {
                    let owner = commands::Owner::Channel(channel.to_owned());
                    self.commands
                        .get(owner, Some(&bot), fetch)
                        .await
                        .inspect_err(|error| tracing::debug!(%error, "no command index for a DM"))
                        .ok()
                }
                None => None,
            },
        };
        let own = self
            .commands
            .get(commands::Owner::User, None, fetch)
            .await?;
        Ok(match place {
            Some(place) => Arc::new(own.merged(&place)),
            None => own,
        })
    }

    fn dm_bot(&self, channel: &str) -> Option<String> {
        let person = self
            .snapshots
            .borrow()
            .conversations
            .iter()
            .find(|dm| dm.id == channel && !dm.group)?
            .person
            .clone()?;
        self.read_names().is_bot(&person).then_some(person)
    }

    pub fn view(&self, guild: &str, channel: Option<&str>) {
        let _ = self.requests.send(Request::View {
            guild: guild.into(),
            channel: channel.map(str::to_owned),
        });
    }

    pub fn mark_read(&self, guild: &str, channel: &str, sync: bool) {
        let _ = self.requests.send(Request::MarkRead {
            guild: guild.into(),
            channel: channel.into(),
            sync,
        });
    }

    pub fn mark_unread(&self, channel: &str, last: u64, mentions: u64, sync: bool) {
        let _ = self.requests.send(Request::MarkUnread {
            channel: channel.into(),
            last,
            mentions,
            sync,
        });
    }

    pub async fn history(&self, guild: &str, channel: &str, span: Span<'_>) -> Result<Page> {
        let around = match span {
            Span::Around(id) => id.parse::<u64>().ok(),
            _ => None,
        };
        let values = self.api.messages(channel, span).await?;
        let (mut messages, _) = self.learn(guild, &values, false);
        messages.sort_by_key(Message::order);
        let ids = || {
            values
                .iter()
                .filter_map(|value| value["id"].as_str()?.parse::<u64>().ok())
        };
        let (full, newest) = match around {
            Some(around) => {
                let before = ids().filter(|&id| id < around).count();
                (
                    before + 1 >= PAGE.div_ceil(2),
                    values.len() - before < PAGE / 2,
                )
            }
            None => (values.len() >= PAGE, false),
        };
        Ok(Page {
            messages,
            oldest: ids().min(),
            full,
            newest,
        })
    }

    pub async fn original(&self, guild: &str, channel: &str, id: &str) -> Result<Option<Reply>> {
        let Some(original) = self.api.message(channel, id).await? else {
            return Ok(None);
        };
        self.learn(guild, std::slice::from_ref(&original), false);
        Ok(Some(Reply::of(&original)))
    }

    fn learn(
        &self,
        guild: &str,
        values: &[serde_json::Value],
        wait: bool,
    ) -> (Vec<Message>, Option<oneshot::Receiver<Vec<String>>>) {
        let server = server(guild);
        let mut unknown = HashSet::new();
        {
            let mut names = self.write_names();
            for value in values {
                names.learn_message(server, value);
                if let (Some(guild), Some(author)) = (server, value["author"]["id"].as_str())
                    && !names.knows_member(guild, author)
                {
                    unknown.insert(author.to_owned());
                }
            }
        }
        let mut arrived = None;
        if !unknown.is_empty() {
            let reply = wait.then(|| {
                let (reply, receiver) = oneshot::channel();
                arrived = Some(receiver);
                reply
            });
            let _ = self.requests.send(Request::Members {
                guild: guild.into(),
                users: unknown.into_iter().collect(),
                reply,
            });
        }
        (values.iter().filter_map(message::parse).collect(), arrived)
    }

    async fn learn_authors(&self, guild: &str, values: &[serde_json::Value]) -> Vec<Message> {
        let (messages, arrived) = self.learn(guild, values, true);
        if let Some(arrived) = arrived {
            let _ = tokio::time::timeout(SEARCH_TIMEOUT, arrived).await;
        }
        messages
    }

    pub async fn reactors(
        &self,
        guild: &str,
        channel: &str,
        id: &str,
        emoji: &str,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Reactor>> {
        let users = self.api.reactors(channel, id, emoji, after, limit).await?;
        Ok(self.people(guild, &users).await)
    }

    pub async fn voters(
        &self,
        guild: &str,
        channel: &str,
        id: &str,
        answer: u64,
        after: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Reactor>> {
        let users = self.api.voters(channel, id, answer, after, limit).await?;
        let mut voters = self.people(guild, &users).await;
        if let Some(guild) = server(guild) {
            let names = self.read_names();
            for voter in &mut voters {
                let name = names.server_name(guild, &voter.id);
                voter.name = name.unwrap_or(&voter.username).to_owned();
            }
        }
        Ok(voters)
    }

    pub async fn vote(&self, channel: &str, id: &str, answers: &[u64]) -> Result<()> {
        self.api.vote(channel, id, answers).await
    }

    pub async fn interact(&self, interaction: &interactions::Interaction) -> Result<bool> {
        self.interact_with_files(interaction, Vec::new()).await
    }

    pub async fn run_command(
        &self,
        run: interactions::CommandUse,
        files: Vec<Vec<u8>>,
    ) -> Result<bool> {
        if files.len() != run.files.len() {
            bail!("SelixyYap lost a file of this command. Choose it again.");
        }
        let files = run.files.iter().cloned().zip(files).collect();
        self.interact_with_files(&interactions::Interaction::Command(run), files)
            .await
    }

    pub async fn submit_form(
        &self,
        form: &interactions::Interaction,
        files: Vec<Vec<u8>>,
    ) -> Result<bool> {
        let interactions::Interaction::Modal { files: names, .. } = form else {
            bail!("Only a form carries files.");
        };
        if files.len() != names.len() {
            bail!("SelixyYap lost a file of this form. Choose it again.");
        }
        let files = names.iter().cloned().zip(files).collect();
        self.interact_with_files(form, files).await
    }

    pub async fn autocomplete(&self, run: interactions::CommandUse) -> Result<Option<Value>> {
        let (turn, at_once) = self.autocompletes.start(std::time::Instant::now());
        if !at_once {
            while let Some(due) = self.autocompletes.due()
                && due > std::time::Instant::now()
            {
                tokio::time::sleep_until(due.into()).await;
                if !self.autocompletes.newest(turn) {
                    return Ok(None);
                }
            }
            self.autocompletes.went(turn);
        }
        let session = self.session().await?;
        let mut live = self.live.subscribe();
        let interaction = interactions::Interaction::Autocomplete(run);
        self.api
            .interact(&interaction.body(&session, &[]), false)
            .await?;
        let nonce = interaction.nonce();
        let answered = async {
            loop {
                match live.recv().await {
                    Ok(Live::AutocompleteChoices {
                        nonce: answered,
                        choices,
                    }) if answered == nonce => return Ok(choices),
                    Ok(Live::InteractionFailure {
                        nonce: answered,
                        reason,
                    }) if answered == nonce => {
                        return Err(anyhow!(interactions::failure_reason(reason)));
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => {
                        std::future::pending::<()>().await;
                    }
                }
            }
        };
        let Ok(choices) = tokio::time::timeout(interactions::UNANSWERED, answered).await else {
            return Ok(None);
        };
        let choices = choices?;
        Ok(self.autocompletes.newest(turn).then_some(choices))
    }

    async fn session(&self) -> Result<String> {
        let (reply, answer) = oneshot::channel();
        self.requests
            .send(Request::Session(reply))
            .map_err(|_| anyhow!("Discord isn't connected. Restart SelixyYap and try again."))?;
        answer
            .await
            .ok()
            .flatten()
            .context("Discord isn't connected yet. Try again in a moment.")
    }

    async fn interact_with_files(
        &self,
        interaction: &interactions::Interaction,
        files: Vec<(String, Vec<u8>)>,
    ) -> Result<bool> {
        let session = self.session().await?;
        let uploads = self.upload(interaction.channel(), files, None).await?;
        let mut live = self.live.subscribe();
        let body = interaction.body(&session, &uploads);
        let sent = self
            .api
            .interact(&body, interaction.again_when_limited())
            .await;
        if sent.is_err() {
            self.discard(&uploads).await;
        }
        sent?;
        let nonce = interaction.nonce();
        let answered = async {
            loop {
                match live.recv().await {
                    Ok(
                        Live::InteractionSuccess { nonce: answered }
                        | Live::InteractionFailure {
                            nonce: answered, ..
                        },
                    ) if answered == nonce => return,
                    Ok(Live::InteractionModal(form) | Live::InteractionPage(form))
                        if form["nonce"] == nonce =>
                    {
                        return;
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => std::future::pending::<()>().await,
                }
            }
        };
        Ok(tokio::time::timeout(interactions::UNANSWERED, answered)
            .await
            .is_ok())
    }

    pub async fn end_poll(&self, channel: &str, id: &str) -> Result<()> {
        self.api.end_poll(channel, id).await
    }

    async fn people(&self, guild: &str, users: &[serde_json::Value]) -> Vec<Reactor> {
        let in_server = server(guild);
        let unknown: Vec<String> = {
            let mut names = self.write_names();
            for user in users {
                names.learn_user(user);
            }
            users
                .iter()
                .filter_map(|user| user["id"].as_str())
                .filter(|user| in_server.is_some_and(|guild| !names.knows_member(guild, user)))
                .map(str::to_owned)
                .collect()
        };
        if !unknown.is_empty() {
            let (reply, arrived) = oneshot::channel();
            let _ = self.requests.send(Request::Members {
                guild: guild.into(),
                users: unknown,
                reply: Some(reply),
            });
            let _ = tokio::time::timeout(SEARCH_TIMEOUT, arrived).await;
        }
        let me = self.snapshots.borrow().user_id.clone();
        let names = self.read_names();
        users
            .iter()
            .filter_map(|user| {
                let id = user["id"].as_str()?;
                let username = names.username(id).unwrap_or_default().to_owned();
                Some(Reactor {
                    id: id.to_owned(),
                    name: in_server
                        .and_then(|guild| names.name(guild, id))
                        .or_else(|| names.user_name(id))
                        .map_or_else(|| username.clone(), str::to_owned),
                    username,
                    avatar: names.avatar(in_server, id),
                    me: me.as_deref() == Some(id),
                })
            })
            .collect()
    }

    pub async fn pins(&self, guild: &str, channel: &str) -> Result<Vec<Message>> {
        let values = self.api.pins(channel).await?;
        Ok(self.learn_authors(guild, &values).await)
    }

    pub async fn recent_mentions(&self) -> Result<Vec<(String, Message)>> {
        let serde_json::Value::Array(values) = self.api.recent_mentions().await? else {
            bail!("could not understand Discord's answer");
        };
        let snapshot = self.snapshots.borrow().clone();
        let mut by_guild: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for value in values {
            let channel = value["channel_id"].as_str().unwrap_or_default();
            if let Some(guild) = guild_of_channel(&snapshot, channel) {
                by_guild.entry(guild).or_default().push(value);
            }
        }
        let mut found = Vec::new();
        for (guild, values) in by_guild {
            let messages = self.learn_authors(&guild, &values).await;
            found.extend(messages.into_iter().map(|message| (guild.clone(), message)));
        }
        Ok(found)
    }

    pub async fn search(
        &self,
        guild: &str,
        channel: Option<&str>,
        text: &str,
        offset: u32,
    ) -> Result<Found> {
        let query = search::Query::parse(text).map_err(|why| anyhow!(why))?;
        if query.is_empty() {
            bail!("Type something to search for.");
        }
        let in_server = server(guild);
        let channel = match (in_server, channel) {
            (Some(_), _) => "",
            (None, Some(channel)) => channel,
            (None, None) => bail!("SelixyYap can't tell which DM to search."),
        };
        let mut params = query.params();
        for name in &query.channels {
            let Some(guild) = in_server else {
                bail!("in: picks a server's channels, and a DM has none.");
            };
            let id = self
                .channel_named(guild, name)
                .ok_or_else(|| anyhow!("This server has no channel called #{name}."))?;
            params.push(("channel_id", id));
        }
        for name in &query.from {
            params.push(("author_id", self.person_named(guild, name).await?));
        }
        for name in &query.mentions {
            params.push(("mentions", self.person_named(guild, name).await?));
        }
        let mut waited = Duration::ZERO;
        loop {
            let mut answer = self.api.search(in_server, channel, &params, offset).await?;
            if let serde_json::Value::Array(pages) = answer["messages"].take() {
                let values: Vec<_> = pages
                    .into_iter()
                    .filter_map(|mut page| page.get_mut(0).map(serde_json::Value::take))
                    .collect();
                return Ok(Found {
                    total: answer["total_results"].as_u64().unwrap_or_default() as u32,
                    messages: self.learn_authors(guild, &values).await,
                });
            }
            if answer["code"].as_u64() != Some(INDEX_NOT_READY) {
                break;
            }
            let Some(wait) = index_wait(&answer, &mut waited) else {
                break;
            };
            tokio::time::sleep(wait).await;
        }
        Err(anyhow!(
            "Discord is still getting these messages ready to search. Try again in a moment."
        ))
    }

    fn channel_named(&self, guild: &str, name: &str) -> Option<String> {
        let snapshot = self.snapshots.borrow().clone();
        let server = snapshot.servers.iter().find(|server| server.id == guild)?;
        let channels = &server.text_channels;
        channels
            .iter()
            .find(|channel| channel.name == name)
            .or_else(|| {
                channels
                    .iter()
                    .find(|channel| channel.name.eq_ignore_ascii_case(name))
            })
            .map(|channel| channel.id.clone())
    }

    async fn person_named(&self, guild: &str, name: &str) -> Result<String> {
        let found = match server(guild) {
            Some(guild) => self.search_members(guild, name).await?,
            None => self.read_names().find_users(name),
        };
        let called = |id: &String| {
            [self.name(guild, id), self.username(id)]
                .into_iter()
                .flatten()
                .any(|known| known.eq_ignore_ascii_case(name))
        };
        found
            .iter()
            .find(|id| called(id))
            .or(found.first())
            .cloned()
            .ok_or_else(|| anyhow!("SelixyYap can't find anyone called {name} here."))
    }

    pub async fn create_group(&self, users: &[String]) -> Result<String> {
        self.api.create_group(users).await
    }

    pub async fn add_to_group(&self, channel: &str, users: &[String]) -> Result<()> {
        for user in users {
            self.api.add_recipient(channel, user).await?;
        }
        Ok(())
    }

    pub async fn send(
        &self,
        guild: &str,
        channel: &str,
        content: &str,
        options: crate::api::Sending<'_>,
        files: Vec<(String, Vec<u8>)>,
        progress: Option<Arc<UploadProgress>>,
    ) -> Result<Message> {
        let uploads = self.upload(channel, files, progress).await?;
        let sent = self
            .api
            .send(server(guild), channel, content, options, &uploads)
            .await;
        if sent.is_err() {
            self.discard(&uploads).await;
        }
        let value = sent?;
        self.write_names().learn_message(server(guild), &value);
        message::parse(&value).ok_or_else(|| anyhow!("could not understand Discord's answer"))
    }

    async fn upload(
        &self,
        channel: &str,
        files: Vec<(String, Vec<u8>)>,
        progress: Option<Arc<UploadProgress>>,
    ) -> Result<Vec<crate::api::Upload>> {
        let results = futures_util::future::join_all(files.into_iter().map(|(name, data)| {
            let progress = progress.clone();
            async move { self.api.upload(channel, &name, data, progress).await }
        }))
        .await;
        let mut uploads = Vec::with_capacity(results.len());
        let mut failed = None;
        for result in results {
            match result {
                Ok(upload) => uploads.push(upload),
                Err(error) => failed = failed.or(Some(error)),
            }
        }
        match failed {
            Some(error) => {
                self.discard(&uploads).await;
                Err(error)
            }
            None => Ok(uploads),
        }
    }

    async fn discard(&self, uploads: &[crate::api::Upload]) {
        futures_util::future::join_all(uploads.iter().map(|upload| self.api.discard(upload))).await;
    }

    pub async fn post_in_forum(
        &self,
        guild: &str,
        forum: &str,
        title: &str,
        tags: &[String],
        content: &str,
        files: Vec<(String, Vec<u8>)>,
    ) -> Result<String> {
        let archive_after = {
            let snapshot = self.snapshots.borrow();
            let forum = snapshot
                .servers
                .iter()
                .find(|server| server.id == guild)
                .and_then(|server| server.channel(forum))
                .ok_or_else(|| anyhow!("SelixyYap doesn't know that forum."))?;
            match forum.archive_after {
                0 => DEFAULT_ARCHIVE,
                minutes => minutes,
            }
        };
        let uploads = self.upload(forum, files, None).await?;
        let posted = self
            .api
            .create_post(forum, title, archive_after, tags, content, &uploads)
            .await;
        if posted.is_err() {
            self.discard(&uploads).await;
        }
        posted?["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("could not understand Discord's answer"))
    }

    pub async fn send_poll(
        &self,
        guild: &str,
        channel: &str,
        poll: &crate::api::NewPoll,
    ) -> Result<()> {
        let nonce = crate::message::nonce();
        let sent = self.api.send_poll(channel, poll, &nonce).await?;
        self.write_names().learn_message(server(guild), &sent);
        Ok(())
    }

    pub async fn forward(
        &self,
        (guild, channel, id): (&str, &str, &str),
        (target_guild, target): (&str, &str),
        silent: bool,
    ) -> Result<()> {
        let nonce = crate::message::nonce();
        let sent = self
            .api
            .forward(server(guild), channel, id, target, &nonce, silent)
            .await?;
        self.write_names()
            .learn_message(server(target_guild), &sent);
        Ok(())
    }

    pub async fn send_forward_note(
        &self,
        (guild, channel): (&str, &str),
        note: &str,
        silent: bool,
    ) -> Result<()> {
        let nonce = crate::message::nonce();
        let sent = self
            .api
            .send_from("forwarding", channel, note, &nonce, silent)
            .await?;
        self.write_names().learn_message(server(guild), &sent);
        Ok(())
    }

    pub async fn edit(&self, channel: &str, id: &str, content: &str) -> Result<Message> {
        let value = self.api.edit(channel, id, content).await?;
        message::parse(&value).ok_or_else(|| anyhow!("could not understand Discord's answer"))
    }

    pub async fn delete(&self, channel: &str, id: &str) -> Result<()> {
        self.api.delete(channel, id).await
    }

    pub async fn pin(&self, channel: &str, id: &str, pinned: bool) -> Result<()> {
        self.api.pin(channel, id, pinned).await
    }

    pub async fn profile(
        &self,
        guild: &str,
        user: &str,
        kept: impl FnOnce(Profile),
    ) -> Result<Profile> {
        let same = |kept: &&Kept| kept.user == user && kept.guild == guild;
        let member = self.member_face(guild, user);
        let earlier = {
            let profiles = self.lock_profiles();
            let earlier = profiles.iter().find(same);
            if let Some(fresh) =
                earlier.filter(|fresh| fresh.at.elapsed() < PROFILE_AGE && fresh.member == member)
            {
                return Ok(fresh.profile.clone());
            }
            earlier.map(|earlier| earlier.profile.clone())
        };
        let earlier = match earlier {
            Some(earlier) => Some(earlier),
            None => {
                let (guild, user) = (guild.to_owned(), user.to_owned());
                tokio::task::spawn_blocking(move || cache::profile(&guild, &user))
                    .await
                    .ok()
                    .flatten()
            }
        };
        if let Some(earlier) = earlier {
            kept(earlier);
        }
        let value = self.api.profile(user, server(guild)).await?;
        self.keep_profile(guild, user, &value)
    }

    fn keep_profile(&self, guild: &str, user: &str, value: &Value) -> Result<Profile> {
        let same = |kept: &&Kept| kept.user == user && kept.guild == guild;
        let learned = {
            let mut names = self.write_names();
            let before = names.version();
            names.learn_user(&value["user"]);
            if let Some(guild) = server(guild)
                && let Value::Object(member) = &value["guild_member"]
            {
                let mut member = member.clone();
                member.insert("user_id".into(), user.into());
                names.learn_member(guild, &Value::Object(member));
            }
            names.version() != before
        };
        if learned {
            let _ = self.live.send(Live::Names);
        }
        let profile = profile::parse(value, server(guild))
            .ok_or_else(|| anyhow!("could not understand Discord's answer"))?;
        {
            let mut profiles = self.lock_profiles();
            profiles.retain(|old| !same(&old));
            profiles.push(Kept {
                user: user.to_owned(),
                guild: guild.to_owned(),
                at: Instant::now(),
                member: self.member_face(guild, user),
                levels_asked: false,
                profile: profile.clone(),
            });
            if profiles.len() > PROFILES {
                profiles.remove(0);
            }
        }
        let (guild, user, saving) = (guild.to_owned(), user.to_owned(), profile.clone());
        tokio::task::spawn_blocking(move || cache::save_profile(&guild, &user, &saving));
        Ok(profile)
    }

    pub async fn badge_levels(&self, guild: &str, user: &str, badges: &mut [Badge]) -> bool {
        if !badges
            .iter()
            .any(|badge| badge.level_icon.is_some() || badge.link.is_some())
        {
            return false;
        }
        let same = |kept: &&mut Kept| kept.user == user && kept.guild == guild;
        if let Some(kept) = self.lock_profiles().iter_mut().find(same) {
            if kept.levels_asked {
                return false;
            }
            kept.levels_asked = true;
        }
        match self.api.badges(user).await {
            Ok(levels) => profile::with_levels(badges, &levels),
            Err(error) => {
                tracing::debug!(%error, user, "could not fetch badge levels");
                return false;
            }
        }
        if !badges.iter().any(|badge| badge.level.is_some()) {
            return false;
        }
        let saving = self.lock_profiles().iter_mut().find(same).map(|kept| {
            kept.profile.badges = badges.to_vec();
            kept.profile.clone()
        });
        if let Some(saving) = saving {
            let (guild, user) = (guild.to_owned(), user.to_owned());
            tokio::task::spawn_blocking(move || cache::save_profile(&guild, &user, &saving));
        }
        true
    }

    fn member_face(&self, guild: &str, user: &str) -> (Option<String>, String) {
        let names = self.read_names();
        (
            names.nickname(guild, user).map(str::to_owned),
            names.avatar(server(guild), user),
        )
    }

    pub async fn stepping_up<T, F, Work>(&self, mut work: Work) -> Result<T>
    where
        Work: FnMut() -> F,
        F: std::future::Future<Output = Result<T>>,
    {
        let mut token = None;
        loop {
            let result = match token.take() {
                Some(token) => mfa::with_token(token, work()).await,
                None => work().await,
            };
            let error = match result {
                Ok(done) => return Ok(done),
                Err(error) => error,
            };
            let Some(required) = error.downcast_ref::<mfa::Required>() else {
                return Err(error);
            };
            let (id, answered) = self.mfa.ask(required.ticket.clone());
            let _ = self.live.send(Live::MfaRequired {
                id,
                methods: required.methods.clone(),
            });
            match answered.await {
                Ok(mfa::Answer::Token(confirmed)) => token = Some(confirmed),
                Ok(mfa::Answer::Cancelled) | Err(_) => {
                    bail!("Two-factor authentication was cancelled.")
                }
            }
        }
    }

    pub async fn finish_mfa(&self, id: u64, method: mfa::Method, data: &str) -> Result<()> {
        let ticket = self
            .mfa
            .ticket(id)
            .context("That confirmation is no longer waiting.")?;
        let token = self.api.finish_mfa(&ticket, method, data).await?;
        self.mfa.answer(id, mfa::Answer::Token(token));
        Ok(())
    }

    pub async fn send_mfa_sms(&self, id: u64) -> Result<String> {
        let ticket = self
            .mfa
            .ticket(id)
            .context("That confirmation is no longer waiting.")?;
        self.api.send_mfa_sms(&ticket).await
    }

    pub fn cancel_mfa(&self, id: u64) {
        self.mfa.answer(id, mfa::Answer::Cancelled);
    }

    pub async fn own_profile(&self, guild: Option<&str>) -> Result<profile::OwnProfile> {
        Ok(self.own_profile_and_card(guild).await?.0)
    }

    pub async fn own_profile_and_card(
        &self,
        guild: Option<&str>,
    ) -> Result<(profile::OwnProfile, Option<Profile>)> {
        let me = self.snapshots.borrow().user_id.clone();
        let me = me.ok_or_else(|| anyhow!("Discord hasn't said who this account is yet"))?;
        let value = self.api.profile(&me, guild).await?;
        let own = match guild {
            Some(guild) => profile::parse_server(&value, guild),
            None => profile::parse_main(&value),
        }
        .ok_or_else(|| anyhow!("could not understand Discord's answer"))?;
        let card = match guild {
            Some(_) => None,
            None => self.keep_profile(PRIVATE, &me, &value).ok(),
        };
        Ok((own, card))
    }

    pub async fn save_server_profile(
        &self,
        guild: &str,
        member: &Value,
        profile: &Value,
    ) -> Result<()> {
        let saved = async {
            if some(member) {
                self.api.modify_member_me(guild, member).await?;
            }
            if some(profile) {
                self.api.modify_guild_profile(guild, profile).await?;
            }
            Ok(())
        }
        .await;
        self.forget_own_profile(Some(guild));
        saved
    }

    pub async fn guild_profile(&self, guild: &str) -> Result<server_settings::ServerProfile> {
        let profile = self.api.server_profile(guild).await?;
        Ok(server_settings::parse_profile(guild, &profile))
    }

    pub async fn tag_server(&self, guild: &str) -> Result<Option<guild::Profile>> {
        let kept = {
            let servers = self.lock_tag_servers();
            servers
                .iter()
                .find(|kept| kept.guild == guild && kept.at.elapsed() < TAG_SERVER_AGE)
                .map(|kept| kept.profile.clone())
        };
        if let Some(kept) = kept {
            return Ok(kept);
        }
        let profile = match self.api.server_profile(guild).await {
            Ok(answer) => Some(
                guild::Profile::of(guild, &answer)
                    .ok_or_else(|| anyhow!("could not understand Discord's answer"))?,
            ),
            Err(error) if api::code(&error) == Some(MISSING_ACCESS) => None,
            Err(error) => return Err(error),
        };
        let mut servers = self.lock_tag_servers();
        servers.retain(|kept| kept.guild != guild);
        servers.push(KeptServer {
            guild: guild.to_owned(),
            at: Instant::now(),
            profile: profile.clone(),
        });
        if servers.len() > PROFILES {
            servers.remove(0);
        }
        Ok(profile)
    }

    pub async fn save_guild_profile(
        &self,
        guild: &str,
        body: &Value,
    ) -> Result<server_settings::ServerProfile> {
        let profile = self.api.modify_server_profile(guild, body).await?;
        Ok(server_settings::parse_profile(guild, &profile))
    }

    pub async fn guild_settings(&self, guild: &str) -> Result<server_settings::GuildSettings> {
        let settings = self.api.guild(guild).await?;
        Ok(server_settings::parse_guild(&settings))
    }

    pub async fn save_guild_settings(
        &self,
        guild: &str,
        body: &Value,
    ) -> Result<server_settings::GuildSettings> {
        let settings = self.api.modify_guild(guild, body).await?;
        Ok(server_settings::parse_guild(&settings))
    }

    pub async fn bans(
        &self,
        guild: &str,
        after: Option<&str>,
    ) -> Result<Vec<server_settings::Ban>> {
        let bans = self.api.bans(guild, after).await?;
        Ok(parse_bans(&bans))
    }

    pub async fn search_bans(&self, guild: &str, query: &str) -> Result<Vec<server_settings::Ban>> {
        let (ids, names): (Vec<&str>, Vec<&str>) = query
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .partition(|part| {
                (17..=19).contains(&part.len()) && part.bytes().all(|byte| byte.is_ascii_digit())
            });
        let ids: Vec<String> = ids.into_iter().map(str::to_owned).collect();
        let bans = self
            .api
            .search_bans(guild, names.first().copied(), &ids)
            .await?;
        Ok(parse_bans(&bans))
    }

    pub(crate) fn api(&self) -> &Api {
        &self.api
    }

    pub(crate) fn premium_type(&self) -> u8 {
        let snapshot = self.snapshots.borrow();
        snapshot.account.as_ref().map_or(0, |account| account.premium_type)
    }

    pub async fn audit_log(
        &self,
        guild: &str,
        before: Option<&str>,
        user: Option<&str>,
        action: Option<u16>,
    ) -> Result<Value> {
        self.api.audit_log(guild, before, user, action).await
    }

    pub async fn members_search(
        &self,
        guild: &str,
        body: &Value,
    ) -> Result<crate::api::MembersSearch> {
        self.api.search_members(guild, body).await
    }

    pub async fn guild_invites(&self, guild: &str) -> Result<Vec<server_settings::Invite>> {
        let invites = self.api.guild_invites(guild).await?;
        Ok(invites
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(server_settings::parse_invite)
            .collect())
    }

    pub async fn revoke_invite(&self, code: &str) -> Result<()> {
        self.api.revoke_invite(code).await
    }

    pub async fn guild_emojis(&self, guild: &str) -> Result<Vec<server_settings::GuildEmoji>> {
        let emojis = self.api.guild_emojis(guild).await?;
        Ok(emojis
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(server_settings::parse_emoji)
            .collect())
    }

    pub async fn create_emoji(
        &self,
        guild: &str,
        name: &str,
        image: &str,
    ) -> Result<server_settings::GuildEmoji> {
        let emoji = self.api.create_emoji(guild, name, image).await?;
        server_settings::parse_emoji(&emoji).context("could not understand Discord's answer")
    }

    pub async fn rename_emoji(&self, guild: &str, emoji: &str, name: &str) -> Result<()> {
        self.api.rename_emoji(guild, emoji, name).await.map(drop)
    }

    pub async fn delete_emoji(&self, guild: &str, emoji: &str) -> Result<()> {
        self.api.delete_emoji(guild, emoji).await
    }

    pub async fn guild_stickers(&self, guild: &str) -> Result<Vec<server_settings::GuildSticker>> {
        let stickers = self.api.guild_stickers(guild).await?;
        Ok(stickers
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(server_settings::parse_sticker)
            .collect())
    }

    pub async fn create_sticker(
        &self,
        guild: &str,
        fields: [(&str, &str); 3],
        file: (&str, &str, &[u8]),
    ) -> Result<()> {
        self.api.create_sticker(guild, fields, file).await.map(drop)
    }

    pub async fn edit_sticker(
        &self,
        guild: &str,
        sticker: &str,
        name: &str,
        tags: &str,
        description: &str,
    ) -> Result<()> {
        let body = serde_json::json!({"name": name, "tags": tags, "description": description});
        self.api.edit_sticker(guild, sticker, &body).await.map(drop)
    }

    pub async fn delete_sticker(&self, guild: &str, sticker: &str) -> Result<()> {
        self.api.delete_sticker(guild, sticker).await
    }

    pub async fn pause_server(
        &self,
        guild: &str,
        invites: bool,
        dms: bool,
        hours: u8,
    ) -> Result<(Option<u64>, Option<u64>)> {
        let until = (invites || dms).then(|| {
            let end = std::time::SystemTime::now()
                + std::time::Duration::from_secs(u64::from(hours) * 3600);
            chrono::DateTime::<chrono::Utc>::from(end)
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
        });
        let body = serde_json::json!({
            "invites_disabled_until": until.as_ref().filter(|_| invites),
            "dms_disabled_until": until.as_ref().filter(|_| dms),
            "lockdown_duration_hours": (invites || dms).then_some(hours),
        });
        let incidents = self.api.incident_actions(guild, &body).await?;
        Ok(server_settings::parse_incidents(&incidents))
    }

    pub async fn unban(&self, guild: &str, user: &str) -> Result<()> {
        self.api.unban(guild, user).await
    }

    pub async fn set_mfa_level(
        &self,
        guild: &str,
        level: u8,
    ) -> Result<server_settings::GuildSettings> {
        self.api.set_mfa_level(guild, level).await?;
        self.guild_settings(guild).await
    }

    pub async fn delete_guild(&self, guild: &str) -> Result<()> {
        self.api.delete_guild(guild).await
    }

    pub async fn transfer_guild(&self, guild: &str, owner: &str, code: Option<&str>) -> Result<()> {
        self.api.transfer_guild(guild, owner, code).await
    }

    pub async fn send_guild_pincode(&self, guild: &str) -> Result<()> {
        self.api.send_guild_pincode(guild).await
    }

    pub async fn roles_page(&self, guild: &str) -> Result<server_settings::Roles> {
        let (settings, counts) =
            tokio::join!(self.api.guild(guild), self.api.role_member_counts(guild));
        Ok(server_settings::parse_roles_page(&settings?, &counts?))
    }

    pub async fn role_member_counts(&self, guild: &str) -> Result<HashMap<String, u64>> {
        let counts = self.api.role_member_counts(guild).await?;
        Ok(server_settings::parse_roles_page(&Value::Null, &counts).counts)
    }

    pub async fn save_roles(
        &self,
        guild: &str,
        positions: &[(String, i64)],
        role: Option<(&str, &Value)>,
    ) -> Result<()> {
        if !positions.is_empty() {
            let positions: Vec<Value> = positions
                .iter()
                .map(|(id, position)| serde_json::json!({"id": id, "position": position}))
                .collect();
            self.api.move_roles(guild, &Value::Array(positions)).await?;
        }
        if let Some((role, body)) = role {
            self.api.modify_role(guild, role, body).await?;
        }
        Ok(())
    }

    pub async fn create_role(&self, guild: &str, body: &Value) -> Result<String> {
        let role = self.api.create_role(guild, body).await?;
        role["id"]
            .as_str()
            .map(str::to_owned)
            .context("Discord gave no id for the role")
    }

    pub async fn delete_role(&self, guild: &str, role: &str) -> Result<()> {
        self.api.delete_role(guild, role).await
    }

    pub async fn role_members(&self, guild: &str, role: &str) -> Result<Vec<String>> {
        let ids = self.api.role_member_ids(guild, role).await?;
        let ids: Vec<String> = ids
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| Some(id.as_str()?.to_owned()))
            .collect();
        self.ask_members(guild, ids.iter().map(String::as_str))
            .await;
        Ok(ids)
    }

    pub async fn add_role_members(
        &self,
        guild: &str,
        role: &str,
        members: &[String],
    ) -> Result<()> {
        self.api
            .add_role_members(guild, role, members)
            .await
            .map(drop)
    }

    pub async fn remove_role_member(&self, guild: &str, role: &str, user: &str) -> Result<()> {
        self.ask_members(guild, std::iter::once(user)).await;
        let held = self.roles(guild, user);
        if !held.iter().any(|known| known == role) {
            bail!("SelixyYap doesn't know that member's roles yet. Try again.");
        }
        let kept: Vec<String> = held.iter().filter(|held| *held != role).cloned().collect();
        self.api.set_member_roles(guild, user, &kept).await
    }

    pub async fn save_main_profile(
        &self,
        user: &Value,
        profile: &Value,
        server_tag: Option<Option<&str>>,
    ) -> Result<()> {
        let saved = async {
            if some(user) {
                self.api.modify_me(user).await?;
            }
            if some(profile) {
                self.api.modify_profile_me(profile).await?;
            }
            if let Some(server) = server_tag {
                self.api.set_server_tag(server).await?;
            }
            Ok(())
        }
        .await;
        self.forget_own_profile(None);
        saved
    }

    fn forget_own_profile(&self, guild: Option<&str>) {
        let me = self.snapshots.borrow().user_id.clone();
        self.lock_profiles().retain(|kept| {
            Some(&kept.user) != me.as_ref() || guild.is_some_and(|guild| kept.guild != guild)
        });
    }

    pub fn kept_frame(&self, sku: &str) -> Option<Option<Arc<profile::Frame>>> {
        self.frames
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(sku)
            .cloned()
    }

    pub async fn profile_frame(&self, sku: &str) -> Result<Option<Arc<profile::Frame>>> {
        if let Some(kept) = self.kept_frame(sku) {
            return Ok(kept);
        }
        let product = self.api.collectibles_product(sku).await?;
        let frame = profile::frame(&product).map(Arc::from);
        if frame.is_none() {
            tracing::info!(sku, "the shop has no profile frame with this SKU");
        }
        self.frames
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .insert(sku.to_owned(), frame.clone());
        Ok(frame)
    }

    pub async fn profile_effect(&self, sku: &str) -> Result<Option<Arc<profile_effect::Effect>>> {
        let lock = || {
            self.effects
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        };
        if let Some(kept) = lock().iter().find(|effect| effect.sku == sku) {
            return Ok(Some(kept.clone()));
        }
        let asked = Instant::now();
        let product = self.api.collectibles_product(sku).await?;
        let pick = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos() as usize);
        let found = profile_effect::parse(sku, &product, pick);
        let Some(effect) = found else {
            tracing::info!(sku, "the shop has no profile effect with this SKU");
            return Ok(None);
        };
        tracing::info!(
            sku,
            layers = effect.layers.len(),
            ms = asked.elapsed().as_millis() as u64,
            "fetched a profile effect"
        );
        let effect = Arc::new(effect);
        let mut kept = lock();
        kept.retain(|old| old.sku != sku);
        kept.push(effect.clone());
        if kept.len() > EFFECTS {
            kept.remove(0);
        }
        Ok(Some(effect))
    }

    fn lock_feed_place(&self) -> std::sync::MutexGuard<'_, FeedPlace> {
        self.feed_place
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn lock_profiles(&self) -> std::sync::MutexGuard<'_, Vec<Kept>> {
        self.profiles
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn lock_tag_servers(&self) -> std::sync::MutexGuard<'_, Vec<KeptServer>> {
        self.tag_servers
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub async fn answer_request(&self, channel: &str, accept: bool) -> Result<()> {
        if accept {
            self.api.accept_request(channel).await
        } else {
            self.api.ignore_request(channel).await
        }
    }

    pub async fn remove_reaction(
        &self,
        channel: &str,
        id: &str,
        emoji: &str,
        user: &str,
    ) -> Result<()> {
        self.api.remove_reaction(channel, id, emoji, user).await
    }

    pub async fn react(&self, channel: &str, id: &str, emoji: &str, add: bool) -> Result<()> {
        self.api.react(channel, id, emoji, add).await
    }

    pub async fn typing(&self, channel: &str) -> Result<()> {
        self.api.typing(channel).await
    }

    pub async fn ring(&self, channel: &str) -> Result<bool> {
        let stranger = {
            let snapshot = self.snapshots.borrow();
            snapshot
                .conversations
                .iter()
                .find(|conversation| conversation.id == channel)
                .and_then(|conversation| conversation.person.clone())
                .is_some_and(|person| !snapshot.friends.contains(&person))
        };
        if stranger && !self.api.ringable(channel).await? {
            return Ok(false);
        }
        self.api.ring(channel).await?;
        Ok(true)
    }

    pub async fn logout(&self) -> Result<()> {
        self.api.logout().await
    }

    pub async fn add_friend_by_username(&self, username: &str) -> Result<()> {
        self.api.add_friend_by_username(username).await
    }

    pub fn set_custom_status(
        &self,
        custom: Option<CustomStatus>,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        self.change_status_settings(
            move |current| settings::write_custom(current, custom.as_ref(), now_ms()),
            |encoded| Request::CustomStatus(settings::read(encoded).custom.flatten()),
        )
    }

    pub fn set_status(&self, status: &str) -> impl Future<Output = Result<()>> + Send + 'static {
        let status = status.to_owned();
        self.change_status_settings(
            move |current| settings::write_status(current, &status, now_ms()),
            |encoded| {
                Request::Status(
                    settings::read(encoded)
                        .status
                        .unwrap_or_else(|| "online".into()),
                )
            },
        )
    }

    pub fn set_status_until(
        &self,
        status: &str,
        until_ms: u64,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        let status = status.to_owned();
        self.change_status_settings(
            move |current| settings::write_status_until(current, &status, now_ms(), until_ms),
            |encoded| {
                Request::Status(
                    settings::read(encoded)
                        .status
                        .unwrap_or_else(|| "online".into()),
                )
            },
        )
    }

    pub fn set_show_game(&self, shown: bool) -> impl Future<Output = Result<()>> + Send + 'static {
        self.change_status_settings(
            move |current| settings::write_show_game(current, shown),
            move |encoded| Request::ShowGame(settings::read(encoded).show_game.unwrap_or(shown)),
        )
    }

    pub fn set_display(&self, edit: Edit) -> impl Future<Output = Result<()>> + Send + 'static {
        self.change_part(edit.part(), move |current| {
            display_settings::write(current, edit)
        })
    }

    pub(crate) fn change_part(
        &self,
        part: Part,
        change: impl FnOnce(&[u8]) -> Vec<u8>,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        let (writes, sent) = {
            let snapshot = self.snapshots.borrow();
            let empty = snapshot
                .status_settings
                .as_ref()
                .map(|_| Arc::<[u8]>::from(Vec::new()));
            match part {
                Part::Appearance => (
                    &self.appearance_writes,
                    snapshot.appearance_settings.clone().or(empty),
                ),
                Part::TextAndImages => {
                    (&self.text_writes, snapshot.text_settings.clone().or(empty))
                }
            }
        };
        self.change_settings(
            writes,
            sent,
            move |bytes| display_settings::encode(part, bytes),
            change,
            |encoded| Request::Display(display_settings::read(encoded)),
        )
    }

    fn change_status_settings(
        &self,
        change: impl FnOnce(&[u8]) -> Vec<u8>,
        then: impl FnOnce(&str) -> Request + Send + 'static,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        let sent = self.snapshots.borrow().status_settings.clone();
        self.change_settings(
            &self.status_writes,
            sent,
            settings::encode_status,
            change,
            then,
        )
    }

    fn change_settings(
        &self,
        writes: &Arc<StatusWrites>,
        sent: Option<Arc<[u8]>>,
        encode: impl Fn(&[u8]) -> String + Send + 'static,
        change: impl FnOnce(&[u8]) -> Vec<u8>,
        then: impl FnOnce(&str) -> Request + Send + 'static,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        let changed = {
            let mut pending = writes.lock();
            if pending.writing == 0 && (pending.status.is_none() || pending.seen != sent) {
                pending.status = sent.as_deref().map(<[u8]>::to_vec);
                pending.seen = sent;
            }
            match pending.status.as_deref().map(change) {
                Some(status) => {
                    pending.status = Some(status);
                    pending.writing += 1;
                    Ok(())
                }
                None => Err(anyhow!("Discord hasn't sent this account's settings yet")),
            }
        };
        let (api, writes, requests) = (self.api.clone(), writes.clone(), self.requests.clone());
        async move {
            changed?;
            let _turn = writes.sending.lock().await;
            let (status, unsent) = {
                let pending = writes.lock();
                let status = pending.status.clone().unwrap_or_default();
                let unsent = pending.sent.as_ref() != Some(&status);
                (status, unsent)
            };
            let result = if unsent {
                api.set_user_settings(&encode(&status)).await
            } else {
                Ok(())
            };
            {
                let mut pending = writes.lock();
                pending.writing -= 1;
                match &result {
                    Ok(()) => pending.sent = Some(status.clone()),
                    Err(_) if pending.writing == 0 => {
                        pending.status = None;
                        pending.sent = None;
                    }
                    Err(_) => {}
                }
            }
            result?;
            let _ = requests.send(then(&encode(&status)));
            Ok(())
        }
    }

    pub fn set_inactive(&self, since: Option<u64>, show_idle: bool) {
        let _ = self.requests.send(Request::Inactive(since, show_idle));
    }

    pub fn reconnect(&self) {
        let _ = self.requests.send(Request::Reconnect);
    }

    pub async fn gifs_trending(&self) -> Result<crate::gifs::Trending> {
        Ok(crate::gifs::Trending::parse(
            &self.api.gifs_trending().await?,
        ))
    }

    pub async fn gifs_trending_gifs(&self) -> Result<Vec<crate::gifs::Gif>> {
        Ok(crate::gifs::parse_list(
            &self.api.gifs_trending_gifs().await?,
        ))
    }

    pub async fn gifs_search(&self, query: &str) -> Result<Vec<crate::gifs::Gif>> {
        Ok(crate::gifs::parse_list(&self.api.gifs_search(query).await?))
    }

    pub async fn gifs_suggest(&self, query: &str, limit: u32) -> Result<Vec<String>> {
        let terms = self.api.gifs_suggest(query, limit).await?;
        Ok(terms
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|term| term.as_str().map(str::to_owned))
            .collect())
    }

    pub async fn gif_select(&self, id: &str, query: &str) -> Result<()> {
        self.api.gif_select(id, query).await
    }

    pub async fn kept_sticker_packs(&self) -> Option<cache::KeptStickerPacks> {
        tokio::task::spawn_blocking(cache::sticker_packs)
            .await
            .ok()
            .flatten()
    }

    pub async fn sticker_packs(&self) -> Result<Vec<crate::stickers::Collection>> {
        let answer = self.api.sticker_packs().await?;
        let packs = crate::stickers::packs(&answer);
        let kept = packs.clone();
        let _ = tokio::task::spawn_blocking(move || cache::keep_sticker_packs(kept)).await;
        Ok(packs)
    }

    pub async fn send_sticker(&self, guild: &str, channel: &str, id: &str) -> Result<()> {
        let nonce = crate::message::nonce();
        let sent = self.api.send_sticker(channel, id, &nonce).await?;
        self.write_names().learn_message(server(guild), &sent);
        Ok(())
    }

    pub async fn kept_favorite_gifs(&self) -> Option<Vec<crate::gifs::Favorite>> {
        tokio::task::spawn_blocking(cache::favorite_gifs)
            .await
            .ok()
            .flatten()
    }

    pub async fn favorite_gifs(&self) -> Result<Vec<crate::gifs::Favorite>> {
        Ok(self.favorite_gifs_and_emojis().await?.0)
    }

    pub async fn favorite_gifs_and_emojis(
        &self,
    ) -> Result<(Vec<crate::gifs::Favorite>, crate::frecency::Emojis)> {
        let settings = self.api.frecency_settings().await?;
        let favorites = crate::gifs::read_favorites(&settings).unwrap_or_default();
        keep_favorite_gifs(favorites.clone()).await;
        Ok((
            favorites,
            crate::frecency::read_emojis(&settings).unwrap_or_default(),
        ))
    }

    pub async fn places_used(&self) -> Result<Vec<(String, crate::frecency::Uses)>> {
        let settings = self.api.frecency_settings().await?;
        Ok(crate::frecency::read_places(&settings).unwrap_or_default())
    }

    pub async fn set_favorite_gifs(&self, favorites: &[crate::gifs::Favorite]) -> Result<()> {
        self.api
            .set_frecency_settings(&crate::gifs::write_favorites(favorites))
            .await?;
        keep_favorite_gifs(favorites.to_vec()).await;
        Ok(())
    }

    pub async fn set_favorite_emojis(&self, favorites: &[String]) -> Result<()> {
        self.api
            .set_frecency_settings(&crate::frecency::write_favorite_emojis(favorites))
            .await
    }

    pub async fn befriend(&self, user: &str) -> Result<()> {
        let incoming = self
            .snapshots
            .borrow()
            .friend_requests
            .iter()
            .any(|request| request.user_id == user && request.incoming);
        if incoming {
            self.api.accept_friend(user, "Friends").await
        } else {
            self.api.add_friend(user, "User Profile").await
        }
    }

    pub async fn remove_friend_request(&self, user: &str) -> Result<()> {
        self.api.remove_relationship(user, "Friends").await
    }

    pub async fn unfriend(&self, user: &str, location: &str) -> Result<()> {
        self.api.remove_relationship(user, location).await
    }

    pub async fn block(&self, user: &str, block: bool, location: &str) -> Result<()> {
        if block {
            self.api.block(user, location).await
        } else {
            self.api.remove_relationship(user, location).await
        }
    }

    pub async fn ignore(&self, user: &str, ignore: bool) -> Result<()> {
        self.api.ignore(user, ignore).await
    }

    pub async fn set_friend_nickname(&self, user: &str, nickname: &str) -> Result<()> {
        self.api.set_friend_nickname(user, nickname).await
    }

    pub async fn recent_activity(&self, user: &str) -> Result<Vec<profile::RecentEntry>> {
        Ok(profile::recent_entries(&self.api.outbox(user).await?))
    }

    pub async fn name_widgets(&self, widgets: &mut [crate::widgets::Widget]) {
        let mut games: Vec<&str> = widgets
            .iter()
            .flat_map(|widget| &widget.games)
            .map(|game| game.id.as_str())
            .collect();
        games.sort_unstable();
        games.dedup();
        let mut known = Vec::new();
        for ids in games.chunks(crate::widgets::GAMES_AT_ONCE) {
            match self.api.games(ids).await {
                Ok(answer) => known.extend(crate::widgets::parse_games(&answer)),
                Err(error) => tracing::debug!(%error, "could not get a board's games"),
            }
        }
        crate::widgets::name_games(widgets, &known);
        let mut applications: Vec<String> = widgets
            .iter()
            .filter_map(|widget| widget.application.clone())
            .collect();
        applications.extend(
            widgets
                .iter()
                .flat_map(|widget| &widget.games)
                .filter(|game| game.icon.is_none())
                .map(|game| game.id.clone()),
        );
        applications.sort_unstable();
        applications.dedup();
        for chunk in applications.chunks(crate::widgets::GAMES_AT_ONCE) {
            let ids: Vec<&str> = chunk.iter().map(String::as_str).collect();
            match self.api.public_applications(&ids).await {
                Ok(answer) => {
                    crate::widgets::name_applications(widgets, &answer);
                    crate::widgets::icon_games(widgets, &answer);
                }
                Err(error) => tracing::debug!(%error, "could not get a board's applications"),
            }
        }
    }

    pub async fn wishlist(&self, id: &str) -> Result<Vec<crate::wishlist::Item>> {
        crate::wishlist::parse(&self.api.wishlist(id).await?)
            .ok_or_else(|| anyhow!("could not understand Discord's answer"))
    }

    pub async fn note(&self, user: &str) -> Result<String> {
        let kept = self
            .notes
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(user)
            .cloned();
        if let Some(kept) = kept {
            return Ok(kept);
        }
        let note = self.api.note(user).await?;
        keep_note(&self.notes, user, &note);
        Ok(note)
    }

    pub async fn set_note(&self, user: &str, note: &str) -> Result<()> {
        self.api.set_note(user, note).await?;
        keep_note(&self.notes, user, note);
        Ok(())
    }

    pub async fn set_member_nick(&self, guild: &str, user: &str, nick: &str) -> Result<()> {
        let me = self.snapshots.borrow().user_id.as_deref() == Some(user);
        self.api
            .set_member_nick(guild, (!me).then_some(user), nick)
            .await
    }

    pub async fn member_role(&self, guild: &str, user: &str, role: &str, add: bool) -> Result<()> {
        self.api.member_role(guild, user, role, add).await
    }

    pub async fn time_out(
        &self,
        guild: &str,
        user: &str,
        until_ms: Option<u64>,
        reason: &str,
    ) -> Result<()> {
        let until = until_ms
            .and_then(|ms| chrono::DateTime::from_timestamp_millis(i64::try_from(ms).ok()?))
            .map(|until| until.to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
        self.api
            .time_out(guild, user, until.as_deref(), reason)
            .await
    }

    pub async fn server_mute(&self, guild: &str, user: &str, mute: bool) -> Result<()> {
        let body = serde_json::json!({ "mute": mute });
        self.api.modify_member_voice(guild, user, &body).await
    }

    pub async fn server_deafen(&self, guild: &str, user: &str, deaf: bool) -> Result<()> {
        let body = serde_json::json!({ "deaf": deaf });
        self.api.modify_member_voice(guild, user, &body).await
    }

    pub async fn move_member(&self, guild: &str, user: &str, channel: Option<&str>) -> Result<()> {
        let body = serde_json::json!({ "channel_id": channel });
        self.api.modify_member_voice(guild, user, &body).await
    }

    pub async fn kick(&self, guild: &str, user: &str, reason: &str) -> Result<()> {
        self.api.kick(guild, user, reason).await
    }

    pub async fn ban(
        &self,
        guild: &str,
        user: &str,
        delete_seconds: u32,
        reason: &str,
    ) -> Result<()> {
        self.api.ban(guild, user, delete_seconds, reason).await
    }

    pub async fn close_dm(&self, channel: &str) -> Result<()> {
        self.api.close_dm(channel).await
    }

    pub async fn delete_mention(&self, message: &str) -> Result<()> {
        self.api.delete_mention(message).await
    }

    pub async fn mute_private(
        &self,
        channel: &str,
        muted: bool,
        seconds: Option<u64>,
    ) -> Result<()> {
        self.change_notifications(PRIVATE, Some(channel), Change::Mute { muted, seconds })
            .await
    }

    pub async fn change_notifications(
        &self,
        guild: &str,
        channel: Option<&str>,
        change: Change,
    ) -> Result<()> {
        let body = change
            .body(channel)
            .ok_or_else(|| anyhow!("Only a server has that setting."))?;
        self.api.guild_settings(guild, &body).await
    }

    pub async fn channel_flags(&self, guild: &str, channel: &str, flags: u64) -> Result<()> {
        let body = crate::notifications::flags_body(guild, channel, flags);
        self.api.guilds_settings(&body).await
    }

    pub async fn show_all_channels(
        &self,
        guild: &str,
        flags: u64,
        follow: &[(String, u64)],
    ) -> Result<()> {
        let body = crate::notifications::show_all_body(flags, follow);
        self.api.guild_settings(guild, &body).await
    }

    pub async fn create_invite(
        &self,
        channel: &str,
        max_age: u32,
        max_uses: u32,
    ) -> Result<String> {
        self.api.create_invite(channel, max_age, max_uses).await
    }

    pub async fn send_invite(&self, user: &str, channel: &str) -> Result<()> {
        let code = self.api.create_invite_once(channel).await?;
        let dm = self.dm_with(user).await?;
        let link = format!("https://discord.gg/{code}");
        let nonce = crate::message::nonce();
        let sent = self
            .api
            .send_from("context_menu", &dm, &link, &nonce, false)
            .await?;
        self.write_names().learn_message(None, &sent);
        Ok(())
    }

    pub async fn invite(&self, code: &str, typed: Option<&str>) -> Result<invite::Preview> {
        let invite = self.api.resolve_invite(code, typed).await?;
        invite::Preview::of(&invite).context("This invite isn't to a server.")
    }

    pub async fn join_invite(
        &self,
        preview: &invite::Preview,
        from: invite::JoinFrom,
        captcha: impl FnMut(&str),
    ) -> Result<invite::Joined> {
        let (reply, answer) = oneshot::channel();
        self.requests
            .send(Request::Session(reply))
            .map_err(|_| anyhow!("Discord isn't connected. Restart SelixyYap and try again."))?;
        let session = answer
            .await
            .ok()
            .flatten()
            .context("Discord isn't connected yet. Try again in a moment.")?;
        let (api, session, context) = (&self.api, &session, &preview.context(from));
        let answer = crate::captcha::solving(
            |solved| async move {
                let solved = solved
                    .as_ref()
                    .map(|(captcha, solution)| (captcha, solution.as_str()));
                api.accept_invite(&preview.code, session, context, solved)
                    .await
            },
            captcha,
        )
        .await?;
        Ok(invite::Joined::of(&answer, preview))
    }

    pub async fn guild_preview(&self, guild: &str) -> Result<guild::Preview> {
        let preview = self.api.guild_preview(guild).await?;
        guild::Preview::of(&preview).context("Discord didn't answer with a server.")
    }

    pub async fn scheduled_event(
        &self,
        guild: &str,
        event: &str,
    ) -> Result<scheduled_event::Preview> {
        let found = self.api.scheduled_event(guild, event).await?;
        let own = self.api.own_scheduled_events(guild).await?;
        let interested = scheduled_event::interested_in(&own, event);
        scheduled_event::Preview::of(&found, interested)
            .context("This event is not in that server.")
    }

    pub async fn create_event(
        &self,
        guild: &str,
        name: &str,
        location: &str,
        starts_ms: u64,
        ends_ms: u64,
    ) -> Result<String> {
        let body = scheduled_event::new_body(name, location, starts_ms, ends_ms);
        let created = self.api.create_scheduled_event(guild, &body).await?;
        created["id"]
            .as_str()
            .map(str::to_owned)
            .context("Discord did not return the new event.")
    }

    pub async fn set_event_interest(
        &self,
        guild: &str,
        event: &str,
        interested: bool,
    ) -> Result<()> {
        self.api
            .set_scheduled_event_interest(guild, event, interested)
            .await
    }

    pub async fn gift(&self, code: &str) -> Result<gift::Preview> {
        let gift = self.api.gift_code(code).await?;
        gift::Preview::of(&gift).context("Discord didn't answer with a gift.")
    }

    pub async fn redeem_gift(&self, code: &str, channel: Option<&str>) -> Result<()> {
        self.api.redeem_gift_code(code, channel).await.map(drop)
    }

    pub async fn oauth_preview(&self, request: &oauth::Request) -> Result<oauth::Preview> {
        let answer = self.api.oauth_preview(&request.preview_query()).await?;
        oauth::Preview::of(&answer, request).context("Discord doesn't know that application.")
    }

    pub async fn authorize_oauth(
        &self,
        request: &oauth::Request,
        guild: Option<&str>,
    ) -> Result<String> {
        let answer = self
            .api
            .authorize_oauth(
                &request.authorize_query(),
                request.user_install,
                guild,
                request.permissions,
            )
            .await?;
        answer["location"]
            .as_str()
            .or_else(|| answer["url"].as_str())
            .map(str::to_owned)
            .context("Discord authorized it without saying where to go next.")
    }

    pub async fn channel_settings(&self, channel: &str) -> Result<ChannelSettings> {
        let channel = self.api.channel(channel).await?;
        Ok(ChannelSettings::of(&channel))
    }

    pub async fn create_channel(
        &self,
        guild: &str,
        kind: u8,
        parent: Option<&str>,
        copy_of: Option<&str>,
        settings: &ChannelSettings,
        private: bool,
    ) -> Result<String> {
        let overwrites = if private {
            json!([{"id": guild, "type": 0, "allow": "0", "deny": ready::permission::VIEW_CHANNEL.to_string()}])
        } else {
            json!([])
        };
        let mut body =
            json!({"name": settings.name, "type": kind, "permission_overwrites": overwrites});
        if let Some(source) = copy_of {
            let source = self.api.channel(source).await?;
            for key in [
                "type",
                "permission_overwrites",
                "parent_id",
                "topic",
                "nsfw",
                "rate_limit_per_user",
                "bitrate",
                "user_limit",
                "rtc_region",
            ] {
                if !source[key].is_null() {
                    body[key] = source[key].clone();
                }
            }
        } else if kind == 0 {
            body["topic"] = json!(Some(settings.topic.as_str()).filter(|topic| !topic.is_empty()));
            body["rate_limit_per_user"] = json!(settings.slowmode);
            body["nsfw"] = json!(settings.nsfw);
        }
        if let Some(parent) = parent.filter(|_| copy_of.is_none()) {
            body["parent_id"] = json!(parent);
        }
        let made = self.api.create_channel(guild, &body).await?;
        made["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("Discord made no channel."))
    }

    pub async fn create_server(
        &self,
        template: Option<&str>,
        body: &Value,
    ) -> Result<(String, String)> {
        let guild = self.api.create_guild(template, body).await?;
        let id = guild["id"]
            .as_str()
            .ok_or_else(|| anyhow!("Discord made no server."))?
            .to_owned();
        let channel = guild["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|channel| channel["type"] == 0)
            .min_by_key(|channel| channel["position"].as_i64().unwrap_or(i64::MAX))
            .and_then(|channel| channel["id"].as_str())
            .ok_or_else(|| anyhow!("Discord made no text channel."))?
            .to_owned();
        Ok((id, channel))
    }

    pub async fn edit_channel(
        &self,
        channel: &str,
        text: bool,
        settings: &ChannelSettings,
    ) -> Result<()> {
        let mut body = json!({"name": settings.name});
        if text {
            body["topic"] = json!(settings.topic);
            body["rate_limit_per_user"] = json!(settings.slowmode);
            body["nsfw"] = json!(settings.nsfw);
        }
        self.api.edit_channel(channel, &body).await
    }

    pub async fn move_channels(
        &self,
        guild: &str,
        placements: Vec<ready::Placement>,
        lock: Option<&str>,
    ) -> Result<()> {
        let body: Vec<Value> = placements
            .iter()
            .map(|placement| {
                let mut entry = json!({"id": placement.id, "position": placement.position});
                if let Some(parent) = &placement.parent {
                    entry["parent_id"] = json!(parent);
                }
                if lock == Some(placement.id.as_str()) {
                    entry["lock_permissions"] = json!(true);
                }
                entry
            })
            .collect();
        let (reply, was) = oneshot::channel();
        let _ = self.requests.send(Request::Place {
            guild: guild.into(),
            placements,
            reply: Some(reply),
        });
        let result = self.api.move_channels(guild, &Value::Array(body)).await;
        if result.is_err()
            && let Ok(placements) = was.await
        {
            let _ = self.requests.send(Request::Place {
                guild: guild.into(),
                placements,
                reply: None,
            });
        }
        result
    }

    pub async fn set_server_list(&self, entries: Vec<settings::Folder>) -> Result<()> {
        let (reply, was) = oneshot::channel();
        let _ = self.requests.send(Request::ServerList {
            list: settings::ServerList::of(&entries),
            reply: Some(reply),
        });
        let result = self
            .api
            .set_user_settings(&settings::write_server_list(&entries))
            .await;
        if result.is_err()
            && let Ok(list) = was.await
        {
            let _ = self
                .requests
                .send(Request::ServerList { list, reply: None });
        }
        result
    }

    pub async fn delete_channel(&self, channel: &str) -> Result<()> {
        self.api.delete_channel(channel).await
    }

    pub async fn put_overwrites(
        &self,
        channel: &str,
        overwrites: &[ready::Overwrite],
    ) -> Result<()> {
        for overwrite in overwrites {
            self.api
                .put_overwrite(channel, &overwrite.id, &overwrite_body(overwrite))
                .await?;
        }
        Ok(())
    }

    pub async fn delete_overwrite(&self, channel: &str, id: &str) -> Result<()> {
        self.api.delete_overwrite(channel, id).await
    }

    pub async fn sync_overwrites(
        &self,
        channel: &str,
        overwrites: &[ready::Overwrite],
    ) -> Result<()> {
        let overwrites: Vec<Value> = overwrites.iter().map(overwrite_body).collect();
        self.api
            .edit_channel(channel, &json!({"permission_overwrites": overwrites}))
            .await
    }

    pub async fn open_thread(
        &self,
        guild: &str,
        thread: &str,
        listed: Option<Value>,
        beside: bool,
    ) -> Result<()> {
        let known = self
            .snapshots
            .borrow()
            .servers
            .iter()
            .find(|server| server.id == guild)
            .is_some_and(|server| server.threads.iter().any(|known| known.id == thread));
        let value = match (known, listed) {
            (true, _) => None,
            (false, Some(value)) => Some(value),
            (false, None) => Some(self.api.channel(thread).await?),
        };
        if let Some(value) = &value
            && (!ready::is_thread(value) || value["guild_id"] != guild)
        {
            bail!("That isn't a thread of this server.");
        }
        let _ = self.requests.send(Request::OpenThread {
            guild: guild.into(),
            id: thread.into(),
            thread: value,
            beside,
        });
        Ok(())
    }

    pub async fn threads(
        &self,
        guild: &str,
        channel: &str,
        name: Option<&str>,
        offset: u32,
    ) -> Result<ThreadPage> {
        let mut waited = Duration::ZERO;
        loop {
            let answer = self.api.search_threads(channel, name, offset).await?;
            if let Some(found) = answer["threads"].as_array() {
                return Ok(self.thread_page(guild, &answer, found).await);
            }
            if answer["code"].as_u64() != Some(INDEX_NOT_READY) {
                bail!("could not understand Discord's answer");
            }
            let Some(wait) = index_wait(&answer, &mut waited) else {
                break;
            };
            tokio::time::sleep(wait).await;
        }
        Err(anyhow!(
            "Discord is still getting these threads ready to search. Try again in a moment."
        ))
    }

    async fn thread_page(&self, guild: &str, answer: &Value, found: &[Value]) -> ThreadPage {
        let threads = self.listed_page(guild, answer, found);
        let forum = {
            let snapshot = self.snapshots.borrow();
            let parent = threads.first().and_then(|thread| thread.parent.as_deref());
            snapshot
                .servers
                .iter()
                .find(|server| server.id == guild)
                .and_then(|server| server.channel(parent?))
                .is_some_and(|parent| parent.forum.is_some())
        };
        let starters = match forum {
            true => {
                let first = answer["first_messages"].as_array();
                let posts = threads.iter().map(|thread| {
                    let message = first
                        .into_iter()
                        .flatten()
                        .find(|message| message["channel_id"].as_str() == Some(thread.id.as_str()));
                    (thread.id.as_str(), message)
                });
                self.starters(guild, posts)
            }
            false => vec![],
        };
        let people = threads
            .iter()
            .filter_map(|thread| thread.thread.as_ref()?.owner.as_deref())
            .chain(
                starters
                    .iter()
                    .filter_map(|(_, starter)| Some(starter.as_ref()?.author.as_str())),
            );
        self.ask_members(guild, people).await;
        ThreadPage {
            threads,
            more: answer["has_more"].as_bool().unwrap_or(false),
            starters,
        }
    }

    pub async fn posts(&self, guild: &str, forum: &str, posts: &[&str]) -> Result<Starters> {
        let posts = &posts[..posts.len().min(api::POSTS_PER_ASK)];
        let answer = self.api.post_data(forum, posts).await?;
        let Some(found) = answer["threads"].as_object() else {
            bail!("could not understand Discord's answer");
        };
        {
            let mut names = self.write_names();
            for data in found.values() {
                if data["owner"].is_object() {
                    names.learn_member(guild, &data["owner"]);
                }
            }
        }
        let starters = self.starters(
            guild,
            posts.iter().map(|post| {
                let message =
                    Some(&found[*post]["first_message"]).filter(|first| first.is_object());
                (*post, message)
            }),
        );
        let authors = starters
            .iter()
            .filter_map(|(_, starter)| Some(starter.as_ref()?.author.as_str()));
        self.ask_members(guild, authors).await;
        Ok(starters)
    }

    fn starters<'a>(
        &self,
        guild: &str,
        posts: impl Iterator<Item = (&'a str, Option<&'a Value>)>,
    ) -> Starters {
        let mut names = self.write_names();
        posts
            .map(|(post, message)| {
                let starter = message.and_then(|message| {
                    names.learn_message(Some(guild), message);
                    forum::Starter::of(message)
                });
                (post.to_owned(), starter)
            })
            .collect()
    }

    pub async fn activity_feed(&self) -> Result<activity_feed::Feed> {
        let token = self.lock_feed_place().token.clone();
        let value = self.api.activity_feed(token.as_deref()).await?;
        let feed = activity_feed::parse(&value);
        *self.lock_feed_place() = FeedPlace {
            token: feed.refresh_token.clone(),
            stale_after_ms: feed.stale_after_ms,
        };
        Ok(feed)
    }

    pub fn activity_feed_stale_wait(&self, refresh_after_ms: Option<u64>) -> Duration {
        Duration::from_millis(
            refresh_after_ms
                .or(self.lock_feed_place().stale_after_ms)
                .unwrap_or(0),
        )
    }

    pub async fn activity_people(
        &self,
        guild: &str,
        channel: &str,
        users: &[Arc<str>],
    ) -> Vec<activity_feed::Person> {
        let shown = {
            let snapshot = self.snapshots.borrow();
            snapshot
                .servers
                .iter()
                .find(|server| server.id == guild)
                .is_some_and(|server| {
                    activity_feed::shown_in(server.activity_feed, server.member_count)
                })
        };
        if !shown {
            return Vec::new();
        }
        self.ask_members(guild, users.iter().map(|user| &**user))
            .await;
        let snapshot = self.snapshots.borrow().clone();
        let Some(server) = snapshot.servers.iter().find(|server| server.id == guild) else {
            return Vec::new();
        };
        let Some(open) = server
            .text_channels
            .iter()
            .chain(&server.voice_channels)
            .find(|found| found.id == channel)
        else {
            return Vec::new();
        };
        let names = self.read_names();
        users
            .iter()
            .filter(|user| names.knows_member(guild, user))
            .filter(|user| {
                server.channel_permissions(open, user, names.roles(guild, user))
                    & ready::permission::VIEW_CHANNEL
                    != 0
            })
            .filter_map(|user| {
                Some(activity_feed::Person {
                    id: user.clone(),
                    name: names.name(guild, user)?.into(),
                    avatar: names.avatar(Some(guild), user).into(),
                })
            })
            .collect()
    }

    pub async fn learn_members(&self, guild: &str, users: &[String]) {
        self.ask_members(guild, users.iter().map(String::as_str))
            .await;
    }

    async fn ask_members<'a>(&self, guild: &str, people: impl Iterator<Item = &'a str>) {
        let unknown: HashSet<String> = {
            let names = self.read_names();
            people
                .filter(|person| !names.knows_member(guild, person))
                .map(str::to_owned)
                .collect()
        };
        if unknown.is_empty() {
            return;
        }
        let (reply, arrived) = oneshot::channel();
        let _ = self.requests.send(Request::Members {
            guild: guild.into(),
            users: unknown.into_iter().collect(),
            reply: Some(reply),
        });
        let _ = tokio::time::timeout(SEARCH_TIMEOUT, arrived).await;
    }

    fn listed_page(&self, guild: &str, answer: &Value, found: &[Value]) -> Vec<ready::Channel> {
        let snapshot = self.snapshots.borrow().clone();
        let server = snapshot.servers.iter().find(|server| server.id == guild);
        let me = snapshot.user_id.as_deref().unwrap_or_default();
        let members = answer["members"].as_array();
        let mut threads = Vec::with_capacity(found.len());
        let mut listed = self.lock_listed();
        for value in found {
            let Some(mut thread) = ready::parse_thread(value) else {
                continue;
            };
            if let Some(member) = members
                .into_iter()
                .flatten()
                .find(|member| member["id"].as_str() == Some(thread.id.as_str()))
                && let Some(details) = thread.thread.as_deref_mut()
            {
                details.join(member);
            }
            if let Some(server) = server
                && server.access(&thread, me, &server.marks.roles) == ready::Access::Hidden
            {
                continue;
            }
            listed.insert(thread.id.clone(), value.clone());
            threads.push(thread);
        }
        threads
    }

    pub async fn start_thread(
        &self,
        guild: &str,
        channel: &str,
        message: Option<&str>,
        name: &str,
        private: bool,
        location: &str,
    ) -> Result<String> {
        let (announcement, archive_after) = {
            let snapshot = self.snapshots.borrow();
            let parent = snapshot
                .servers
                .iter()
                .find(|server| server.id == guild)
                .and_then(|server| server.channel(channel))
                .ok_or_else(|| anyhow!("SelixyYap doesn't know that channel."))?;
            (parent.announcement, parent.archive_after)
        };
        let kind = match (private, announcement) {
            (true, false) => ready::PRIVATE_THREAD,
            (true, true) => bail!("An announcement channel has no private threads."),
            (false, true) => ready::ANNOUNCEMENT_THREAD,
            (false, false) => ready::PUBLIC_THREAD,
        };
        let body = json!({
            "name": name,
            "type": kind,
            "auto_archive_duration": match archive_after {
                0 => DEFAULT_ARCHIVE,
                minutes => minutes,
            },
            "location": location,
        });
        let thread = self.api.create_thread(channel, message, &body).await?;
        thread["id"]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| anyhow!("could not understand Discord's answer"))
    }

    pub fn listed_thread(&self, thread: &str) -> Option<Value> {
        self.lock_listed().get(thread).cloned()
    }

    pub fn forget_listed_threads(&self) {
        let mut listed = self.lock_listed();
        listed.clear();
        listed.shrink_to_fit();
    }

    fn lock_listed(&self) -> std::sync::MutexGuard<'_, HashMap<String, Value>> {
        self.listed_threads
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn beside(&self, guild: &str, thread: Option<&str>) {
        let _ = self.requests.send(Request::Beside {
            guild: guild.into(),
            thread: thread.map(str::to_owned),
        });
    }

    pub async fn join_thread(&self, thread: &str, join: bool, location: &str) -> Result<()> {
        self.api.thread_member(thread, join, location).await
    }

    pub async fn leave_server(&self, guild: &str) -> Result<()> {
        self.api.leave_guild(guild).await
    }

    pub async fn leave_group(&self, channel: &str, silent: bool) -> Result<()> {
        self.api.leave_group(channel, silent).await
    }

    pub async fn decline(&self, channel: &str) -> Result<()> {
        let me = self.snapshots.borrow().user_id.clone().unwrap_or_default();
        self.api.stop_ringing(channel, &me).await
    }

    pub async fn stream_preview(&self, stream_key: &str, thumbnail: &str) -> Result<()> {
        self.api.stream_preview(stream_key, thumbnail).await
    }

    pub async fn download(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        self.fetch(url, limit, true).await
    }

    pub async fn download_head(&self, url: &str, last_byte: u64) -> Result<FileHead> {
        self.api.download_head(url, last_byte).await
    }

    pub async fn download_now(&self, url: &str, limit: usize) -> Result<Vec<u8>> {
        self.fetch(url, limit, false).await
    }

    pub async fn kept_picture(&self, url: &str, limit: usize) -> Option<Vec<u8>> {
        cache::picture(url).await.filter(|kept| kept.len() <= limit)
    }

    async fn fetch(&self, url: &str, limit: usize, queued: bool) -> Result<Vec<u8>> {
        let icon;
        let url = match activity::icon_application(url) {
            Some(application) => {
                icon = self
                    .application_icon(application)
                    .await?
                    .context("the application has no icon")?;
                icon.as_str()
            }
            None => url,
        };
        if let Some(kept) = cache::picture(url).await.filter(|kept| kept.len() <= limit) {
            tracing::trace!(%url, bytes = kept.len(), "read a Discord picture from cache");
            return Ok(kept);
        }
        tracing::trace!(%url, queued, "fetching a Discord picture from network");
        let data = if queued {
            self.api.download(url, limit).await?
        } else {
            self.api.download_now(url, limit).await?
        };
        cache::keep_picture(url, data)
            .await
            .context("the picture was lost while it was kept")
    }

    async fn application_icon(&self, application: &str) -> Result<Option<String>> {
        let lock = || {
            self.application_icons
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        };
        if let Some(known) = lock().get(application) {
            return Ok(known.clone());
        }
        let found = self.api.public_applications(&[application]).await?;
        let icon = found
            .as_array()
            .into_iter()
            .flatten()
            .find(|found| found["id"] == application)
            .and_then(activity::icon_url);
        lock().insert(application.to_owned(), icon.clone());
        Ok(icon)
    }

    pub async fn download_into(
        &self,
        url: &str,
        file: &mut std::fs::File,
        limit: u64,
    ) -> Result<u64> {
        self.api.download_into(url, file, limit).await
    }

    pub async fn download_part(
        &self,
        url: &str,
        from: u64,
        to: Option<u64>,
        limit: u64,
    ) -> Result<
        api::FilePart<
            impl futures_util::Stream<Item = Result<impl std::ops::Deref<Target = [u8]> + Send + use<>>>
            + Send
            + Unpin
            + use<>,
        >,
    > {
        self.api.download_part(url, from, to, limit).await
    }

    pub fn names_version(&self) -> u64 {
        self.read_names().version()
    }

    pub fn name(&self, guild: &str, user: &str) -> Option<String> {
        self.read_names().name(guild, user).map(str::to_owned)
    }

    pub fn username(&self, user: &str) -> Option<String> {
        self.read_names().username(user).map(str::to_owned)
    }

    pub fn avatar(&self, guild: Option<&str>, user: &str) -> String {
        self.read_names().avatar(guild.and_then(server), user)
    }

    pub fn joined_at(&self, guild: &str, user: &str) -> Option<u64> {
        self.read_names().joined_at(guild, user)
    }

    pub fn server_tag(&self, user: &str) -> Option<crate::message::Tag> {
        self.read_names().server_tag(user).cloned()
    }

    pub fn decoration(&self, guild: Option<&str>, user: &str) -> Option<Arc<str>> {
        self.read_names().decoration(guild.and_then(server), user)
    }

    pub fn nameplate(
        &self,
        guild: Option<&str>,
        user: &str,
    ) -> Option<crate::collectibles::Nameplate> {
        self.read_names().nameplate(guild.and_then(server), user)
    }

    pub fn style(&self, guild: Option<&str>, user: &str) -> Option<crate::collectibles::Style> {
        self.read_names().style(guild.and_then(server), user)
    }

    pub fn roles(&self, guild: &str, user: &str) -> Arc<[String]> {
        self.read_names()
            .shared_roles(guild, user)
            .unwrap_or_default()
    }

    pub async fn search_members(&self, guild: &str, query: &str) -> Result<Vec<String>> {
        let (reply, found) = oneshot::channel();
        self.requests
            .send(Request::Search {
                guild: guild.into(),
                query: query.into(),
                reply,
            })
            .map_err(|_| anyhow!("Discord is offline."))?;
        tokio::time::timeout(SEARCH_TIMEOUT, found)
            .await
            .map_err(|_| anyhow!("Discord didn't answer the search."))?
            .map_err(|_| anyhow!("Discord disconnected during the search."))
    }

    pub async fn open_dm(&self, user: &str) -> Result<String> {
        self.dm_with(user).await
    }

    async fn dm_with(&self, user: &str) -> Result<String> {
        let listed = self
            .snapshots
            .borrow()
            .conversations
            .iter()
            .find(|conversation| {
                !conversation.group && conversation.person.as_deref() == Some(user)
            })
            .map(|conversation| conversation.id.clone());
        if let Some(dm) = listed {
            return Ok(dm);
        }
        let person = !self.read_names().is_bot(user);
        if person && let Some(wait) = self.lock_new_dms().full(Instant::now()) {
            bail!(
                "You started {NEW_DMS} new DMs in the last few minutes, and Discord treats more as spam. Try again in {} min.",
                wait.as_secs().div_ceil(60)
            );
        }
        let dm = self.api.open_dm(user).await?;
        if person {
            self.lock_new_dms().push(Instant::now());
        }
        Ok(dm)
    }

    fn lock_new_dms(&self) -> std::sync::MutexGuard<'_, limits::Window> {
        self.new_dms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn find_people(&self, query: &str) -> Vec<Person> {
        let snapshot = self.snapshots.borrow().clone();
        let me = snapshot.user_id.clone().unwrap_or_default();
        let names = self.read_names();
        let person = |id: &String, friend: bool| Person {
            id: id.clone(),
            name: names.user_name(id).unwrap_or("Discord user").to_owned(),
            avatar: names.avatar(None, id),
            friend,
        };
        let matches = |name: &str| {
            let (name, query) = (name.to_lowercase(), query.to_lowercase());
            name.starts_with(&query) || name.split_whitespace().any(|word| word.starts_with(&query))
        };
        let mut people: Vec<Person> = snapshot
            .friends
            .iter()
            .map(|id| person(id, true))
            .filter(|person| matches(&person.name))
            .collect();
        people.sort_by_key(|person| person.name.to_lowercase());
        if !query.is_empty() {
            for id in names.find_users(query) {
                if id != me && !snapshot.friends.contains(&id) {
                    people.push(person(&id, false));
                }
            }
        }
        people
    }

    pub fn color(&self, server: &Server, user: &str) -> Option<u32> {
        server.color(self.read_names().roles(&server.id, user))
    }

    pub fn render_mentions(
        &self,
        server: Option<&Server>,
        content: &str,
    ) -> (String, Vec<message::Mention>) {
        self.read_names().render_mentions(server, content)
    }

    pub fn members_with_role(&self, guild: &str, role: &str) -> Vec<String> {
        self.read_names().members_with_role(guild, role)
    }

    pub fn render(&self, server: Option<&Server>, content: &str) -> String {
        self.read_names().render(server, content)
    }

    fn read_names(&self) -> std::sync::RwLockReadGuard<'_, Names> {
        self.names
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn write_names(&self) -> std::sync::RwLockWriteGuard<'_, Names> {
        self.names
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub async fn join(&self, guild: &str, channel: &str) -> Result<VoiceServer> {
        let (reply, answer) = oneshot::channel();
        self.requests
            .send(Request::Join {
                guild: guild.into(),
                channel: channel.into(),
                reply,
            })
            .map_err(|_| anyhow!("Discord isn't connected. Restart SelixyYap and try again."))?;
        answer
            .await
            .map_err(|_| anyhow!("Discord disconnected while joining voice."))?
    }

    pub fn leave(&self, guild: &str) {
        let _ = self.requests.send(Request::Leave {
            guild: guild.into(),
        });
    }

    pub fn set_self(&self, guild: &str, channel: &str, mute: bool, deaf: bool, video: bool) {
        let _ = self.requests.send(Request::SelfState {
            guild: guild.into(),
            channel: channel.into(),
            mute,
            deaf,
            video,
        });
    }

    pub async fn go_live(&self, guild: &str, channel: &str) -> Result<StreamServer> {
        let (reply, answer) = oneshot::channel();
        self.requests
            .send(Request::GoLive {
                guild: guild.into(),
                channel: channel.into(),
                reply,
            })
            .map_err(|_| anyhow!("Discord isn't connected. Restart SelixyYap and try again."))?;
        answer
            .await
            .map_err(|_| anyhow!("Discord disconnected while starting the stream."))?
    }

    pub async fn watch(&self, stream_key: &str) -> Result<StreamServer> {
        let (reply, answer) = oneshot::channel();
        self.requests
            .send(Request::Watch {
                stream_key: stream_key.into(),
                reply,
            })
            .map_err(|_| anyhow!("Discord isn't connected. Restart SelixyYap and try again."))?;
        answer
            .await
            .map_err(|_| anyhow!("Discord disconnected while opening the stream."))?
    }

    pub fn end_stream(&self, stream_key: &str) {
        let _ = self.requests.send(Request::EndStream {
            stream_key: stream_key.into(),
        });
    }

    pub fn pause_stream(&self, stream_key: &str, paused: bool) {
        let _ = self.requests.send(Request::PauseStream {
            stream_key: stream_key.into(),
            paused,
        });
    }

    pub fn request_soundboard(&self, guilds: Vec<String>) {
        if !guilds.is_empty() {
            let _ = self.requests.send(Request::Soundboard { guilds });
        }
    }

    pub async fn default_sounds(&self) -> Result<Arc<[soundboard::Sound]>> {
        let mut kept = self.default_sounds.lock().await;
        if let Some(sounds) = kept.as_ref() {
            return Ok(sounds.clone());
        }
        let sounds: Arc<[soundboard::Sound]> = self.api.default_soundboard_sounds().await?.into();
        *kept = Some(sounds.clone());
        Ok(sounds)
    }

    pub async fn send_sound(&self, channel: &str, sound: &soundboard::Sound) -> Result<()> {
        self.api.send_soundboard_sound(channel, sound).await
    }

    pub async fn favorite_sounds(&self) -> Result<Vec<String>> {
        let settings = self.api.frecency_settings().await?;
        Ok(soundboard::read_favorites(&settings).unwrap_or_default())
    }

    pub async fn set_favorite_sounds(&self, favorites: &[String]) -> Result<()> {
        self.api
            .set_frecency_settings(&soundboard::write_favorites(favorites))
            .await
    }

    pub fn set_client_theme(
        &self,
        standard: crate::client_theme::Standard,
        client: Option<&crate::client_theme::ClientTheme>,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        let client = client.cloned();
        self.change_part(Part::Appearance, move |current| {
            crate::client_theme::write(current, standard, client.as_ref())
        })
    }

    pub async fn device_count(&self) -> Result<usize> {
        crate::devices::count(&self.api.auth_sessions().await?)
    }

    pub async fn account_standing(&self) -> Result<u32> {
        crate::standing::state(&self.api.safety_hub().await?)
    }

    pub fn set_developer_mode(
        &self,
        on: bool,
    ) -> impl Future<Output = Result<()>> + Send + 'static {
        self.change_part(Part::Appearance, move |current| {
            crate::developer_mode::write(current, on)
        })
    }

    pub async fn set_soundboard_volume(&self, volume: f32) -> Result<()> {
        let current = self.api.user_settings().await?;
        self.api
            .set_user_settings(&soundboard::write_volume(&current, volume))
            .await
    }

    pub async fn set_afk_timeout(&self, seconds: u64) -> Result<()> {
        let current = self.api.user_settings().await?;
        self.api
            .set_user_settings(&afk::write_timeout(&current, seconds))
            .await
    }

    pub async fn set_stream_previews(&self, shown: bool) -> Result<()> {
        let current = self.api.user_settings().await?;
        self.api
            .set_user_settings(&settings::write_stream_previews(&current, !shown))
            .await
    }

    pub async fn set_join_sound(
        &self,
        server: Option<&str>,
        sound: Option<(&str, Option<&str>)>,
    ) -> Result<()> {
        let current = self.api.user_settings().await?;
        self.api
            .set_user_settings(&soundboard::write_join_sound(&current, server, sound))
            .await
    }

    pub async fn play_join_sound(&self, channel: &str) -> Result<()> {
        let animation = rand::random_range(10..=15);
        self.api.custom_call_sound(channel, animation).await
    }

    pub async fn sound_file(&self, id: &str) -> Result<Vec<u8>> {
        self.api
            .download_now(&soundboard::file(id), SOUND_FILE_LIMIT)
            .await
    }
}

const SOUND_FILE_LIMIT: usize = 1 << 20;

fn server(guild: &str) -> Option<&str> {
    (guild != PRIVATE).then_some(guild)
}

fn guild_of_channel(snapshot: &Snapshot, channel: &str) -> Option<String> {
    let server = snapshot.servers.iter().find(|server| {
        server
            .text_channels
            .iter()
            .chain(&server.voice_channels)
            .any(|known| known.id == channel)
    });
    if let Some(server) = server {
        return Some(server.id.clone());
    }
    snapshot
        .conversations
        .iter()
        .any(|conversation| conversation.id == channel)
        .then(|| PRIVATE.to_owned())
}

fn some(body: &Value) -> bool {
    body.as_object().is_some_and(|fields| !fields.is_empty())
}

pub const DO_NOT_DISTURB: &str = "dnd";
const SEARCH_TIMEOUT: Duration = Duration::from_secs(5);

pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

pub async fn keep_favorite_gifs(favorites: Vec<crate::gifs::Favorite>) {
    let _ = tokio::task::spawn_blocking(move || cache::keep_favorite_gifs(&favorites)).await;
}

fn parse_bans(bans: &Value) -> Vec<server_settings::Ban> {
    bans.as_array()
        .into_iter()
        .flatten()
        .filter_map(server_settings::parse_ban)
        .collect()
}

fn overwrite_body(overwrite: &ready::Overwrite) -> Value {
    json!({
        "id": overwrite.id,
        "type": u8::from(overwrite.member),
        "allow": overwrite.allow.to_string(),
        "deny": overwrite.deny.to_string(),
    })
}
