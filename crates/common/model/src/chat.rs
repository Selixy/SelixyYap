use std::{collections::HashMap, fmt::Write as _, num::NonZeroU64, path::PathBuf, sync::Arc};

use crate::{
    network::{Capabilities, Network},
    voice,
};

pub const MEMBERS_CHUNK: usize = 250;

pub const MAX_MESSAGE_BYTES: usize = 16_000;
pub const MAX_PREVIEW_DOWNLOAD_BYTES: usize = 20 * 1024 * 1024;
pub const PREVIEW_WIDTH: u32 = 550;
pub const PREVIEW_HEIGHT: u32 = 400;
pub const FOUND_PICTURES: usize = 4;
pub const VIEW_WIDTH: u32 = 1920;
pub const VIEW_HEIGHT: u32 = 1200;

pub const DISCORD_STORAGE: &str =
    selixyyap_i18n::i18n::later("chat.the_discord_token_is_stored_in_the_os_cr");

#[cfg(feature = "discord")]
pub use selixyyap_discord::activity::{Activities, Activity, Kind as ActivityKind};

#[cfg(not(feature = "discord"))]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Activity {}
#[cfg(not(feature = "discord"))]
pub type Activities = Arc<[Activity]>;

#[cfg(feature = "discord")]
pub use selixyyap_discord::activity_feed::{
    Entry as FeedEntry,
    Kind as FeedKind,
    Person as FeedPerson,
};

#[cfg(not(feature = "discord"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeedEntry {}
#[cfg(not(feature = "discord"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeedKind {}
#[cfg(not(feature = "discord"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeedPerson {}

#[cfg(feature = "discord")]
pub use selixyyap_discord::commands::CommandIndex;

#[cfg(not(feature = "discord"))]
#[derive(Clone, Debug, PartialEq)]
pub enum CommandIndex {}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ChatRoom {
    pub id: String,
    pub network: Network,
    pub capabilities: Capabilities,
    pub name: String,
    pub direct: bool,
    pub voice: bool,
    pub encrypted: bool,
    pub members: u64,
    pub unread: u64,
    pub mentions: u64,
    pub muted: bool,
    pub last_read: Option<String>,
    pub locked: bool,
    pub join_locked: bool,
    pub read_only: bool,
    pub reacts: Reacts,
    pub slowed: bool,
    pub timed_out_until: Option<u64>,
    pub category: String,
    pub category_id: Option<Arc<str>>,
    pub request: bool,
    pub person: Option<String>,
    pub people: Vec<VoicePerson>,
    pub ringing: Vec<VoicePerson>,
    pub incoming: bool,
    pub avatar: Option<String>,
    pub decoration: Option<Arc<str>>,
    pub nameplate: Option<Arc<Nameplate>>,
    pub style: Option<Arc<NameStyle>>,
    pub upload_limit: u64,
    pub presence: Option<Presence>,
    pub activity: Option<String>,
    pub activities: Activities,
    pub parent: Option<String>,
    pub forum: bool,
    pub mark: ChannelMark,
    pub unlisted: bool,
    pub tag: Option<ServerTag>,
    pub official: bool,
    pub empty: bool,
    pub preview: Option<Box<RequestPreview>>,
    pub voice_started: Option<u64>,
    pub last_activity: Option<u64>,
    pub group: GroupPlace,
    pub thread_owner: Option<ThreadPerson>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct GroupPlace {
    pub community: bool,
    pub parent: Option<String>,
    pub archived: bool,
    pub is_group: bool,
    pub position: u32,
    pub contact: bool,
}

pub fn sort_dms(rooms: &mut [&ChatRoom], pinned: &[String]) {
    rooms.sort_by_key(|room| {
        (
            pinned
                .iter()
                .position(|id| *id == room.id)
                .unwrap_or(usize::MAX),
            std::cmp::Reverse(room.last_activity.unwrap_or(0)),
        )
    });
}

impl ChatRoom {
    pub fn is_large_group(&self) -> bool {
        self.network.is_bridged() && self.members > crate::network::LARGE_GROUP
    }

    pub fn leaves_dms(&self) -> bool {
        self.is_large_group() || self.group.community || self.in_community()
    }

    pub fn in_community(&self) -> bool {
        self.group.parent.is_some()
    }

    pub fn has_text(&self) -> bool {
        !self.voice || self.network == Network::Discord
    }

    pub fn prefetchable(&self) -> bool {
        self.network == Network::Discord
            && !self.voice
            && !self.forum
            && !self.locked
            && !self.request
    }

    pub fn voice_chat(&self) -> bool {
        self.voice && self.has_text() && !self.locked
    }

    pub fn call_encrypted(&self) -> bool {
        self.network == Network::Discord || self.encrypted
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reacts {
    None,
    Existing,
    Any,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ChannelMark {
    pub kind: MarkKind,
    pub private: bool,
    pub age_restricted: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarkKind {
    #[default]
    Plain,
    Announcement,
    Media,
    Stage,
    Rules,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestPreview {
    pub text: String,
    pub at: u64,
}

pub const MAX_FILES: usize = 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomStatus {
    pub text: String,
    pub emoji: Option<String>,
    pub emoji_id: Option<String>,
    pub expires_at_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playing {
    pub name: String,
    pub started_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FriendRequest {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub incoming: bool,
    pub spam: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Blocked {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Friend {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    pub nickname: Option<String>,
    pub avatar: Option<String>,
    pub decoration: Option<Arc<str>>,
    pub presence: Option<Presence>,
    pub activity: Option<String>,
    pub activities: Activities,
    pub since: Option<u64>,
    pub style: Option<Arc<NameStyle>>,
    pub tag: Option<ServerTag>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub image: bool,
    pub spoiler: bool,
}

impl Staged {
    pub fn read(path: PathBuf, limit: u64) -> Result<Self, String> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let metadata = std::fs::metadata(&path)
            .ok()
            .filter(std::fs::Metadata::is_file)
            .ok_or_else(|| format!("SelixyYap could not read {name}."))?;
        if metadata.len() > limit {
            return Err(format!(
                "{name} is {}; files here can be up to {}.",
                file_size(metadata.len()),
                file_size(limit)
            ));
        }
        let image = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                ["png", "jpg", "jpeg", "gif", "webp"].contains(&extension.to_lowercase().as_str())
            });
        Ok(Self {
            path,
            name,
            size: metadata.len(),
            image,
            spoiler: false,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    Invalid,
    TooMany,
    TooLarge(u64),
}

impl Refusal {
    pub fn of(paths: &[PathBuf], staged: usize, limit: u64) -> Option<Self> {
        if paths.is_empty() || !paths.iter().all(|path| path.is_file()) {
            return Some(Self::Invalid);
        }
        if staged + paths.len() > MAX_FILES {
            return Some(Self::TooMany);
        }
        paths
            .iter()
            .any(|path| std::fs::metadata(path).is_ok_and(|metadata| metadata.len() > limit))
            .then_some(Self::TooLarge(limit))
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::Invalid => "Invalid file type",
            Self::TooMany => "Too many uploads!",
            Self::TooLarge(_) => "Your files are too powerful",
        }
    }

    pub fn help(&self) -> String {
        match self {
            Self::Invalid => "That file type is not supported.".into(),
            Self::TooMany => format!("You can only upload {MAX_FILES} files at a time!"),
            Self::TooLarge(limit) => format!(
                "Max file size is {:.2} MB please.",
                *limit as f64 / 1_048_576.
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutgoingFile {
    pub path: PathBuf,
    pub spoiler: bool,
}

impl From<PathBuf> for OutgoingFile {
    fn from(path: PathBuf) -> Self {
        Self {
            path,
            spoiler: false,
        }
    }
}

pub fn file_size(bytes: u64) -> String {
    match bytes {
        0..1_024 => format!("{bytes} B"),
        1_024..1_048_576 => format!("{:.0} KB", bytes as f64 / 1_024.),
        _ => {
            let megabytes = bytes as f64 / 1_048_576.;
            if megabytes.fract() == 0.0 {
                format!("{megabytes:.0} MB")
            } else {
                format!("{megabytes:.1} MB")
            }
        }
    }
}

pub fn sync_list<'a, T: PartialEq + 'a>(
    list: &mut Vec<Arc<T>>,
    items: impl IntoIterator<Item = &'a Arc<T>>,
) -> bool {
    sync_with(
        list,
        items,
        |held, item| Arc::ptr_eq(held, item) || **held == ***item,
        Arc::clone,
    )
}

pub fn share_list<T: PartialEq>(
    list: &mut Vec<Arc<T>>,
    items: impl IntoIterator<Item = T>,
) -> bool {
    sync_with(list, items, |held, item| **held == *item, Arc::new)
}

fn sync_with<T, I>(
    list: &mut Vec<Arc<T>>,
    items: impl IntoIterator<Item = I>,
    same: impl Fn(&Arc<T>, &I) -> bool,
    share: impl Fn(I) -> Arc<T>,
) -> bool {
    let mut changed = false;
    let mut count = 0;
    for item in items {
        match list.get_mut(count) {
            Some(held) if same(held, &item) => {}
            Some(held) => {
                *held = share(item);
                changed = true;
            }
            None => {
                list.push(share(item));
                changed = true;
            }
        }
        count += 1;
    }
    changed |= list.len() > count;
    list.truncate(count);
    if list.capacity() > count + count / 4 {
        list.shrink_to_fit();
    }
    changed
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct VoicePerson {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub muted: bool,
    pub deafened: bool,
    pub server_muted: bool,
    pub server_deafened: bool,
    pub streaming: bool,
    pub video: bool,
    pub elsewhere: bool,
}

#[derive(Clone, Default, PartialEq, Eq, Hash)]
pub struct ChatServer {
    pub id: String,
    pub name: String,
    pub channels: Vec<String>,
    pub discord: bool,
    pub muted: bool,
    pub silent: bool,
    pub unavailable: bool,
    pub icon: Option<String>,
    pub tag: Option<ServerTag>,
    pub folder: Option<ServerFolder>,
    pub hide_muted: bool,
    pub community: bool,
    pub onboarding: bool,
    pub afk_channel: Option<String>,
    pub pinned: Vec<String>,
    pub banner: Option<String>,
    pub verified: bool,
    pub events: Vec<ServerEvent>,
    pub boosts: Option<u32>,
    pub premium_tier: Option<u8>,
}

impl ChatServer {
    pub fn is_group(&self) -> bool {
        !self.discord && Network::of(&self.id).is_bridged()
    }

    pub fn source(&self) -> Option<Network> {
        if self.discord {
            return Some(Network::Discord);
        }
        Some(Network::of(&self.id))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ServerEvent {
    pub id: String,
    pub name: String,
    pub start: i64,
    pub location: Option<String>,
    pub active: bool,
    pub interested: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelPlacement {
    pub room: String,
    pub position: i64,
    pub parent: Option<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerRole {
    pub id: String,
    pub name: String,
    pub position: i64,
    pub color: Option<u32>,
    pub managed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    CreateInvite,
    Kick,
    Ban,
    Moderate,
    ManageRoles,
    ManageChannels,
    ManageServer,
    ChangeNickname,
    ManageNicknames,
    ViewChannel,
    SendMessages,
    ReadHistory,
    CreatePublicThreads,
    CreatePrivateThreads,
    ManageMessages,
    SendPolls,
    ManageThreads,
    Connect,
    Settings,
    MuteMembers,
    DeafenMembers,
    MoveMembers,
    ViewAuditLog,
    ManageExpressions,
    CreateExpressions,
    UseExternalEmojis,
    UseExternalStickers,
    CreateEvents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotifyLevel {
    All,
    Mentions,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notifications {
    pub muted: bool,
    pub muted_until: Option<u64>,
    pub level: Option<NotifyLevel>,
    pub inherited: NotifyLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServerNotifications {
    pub own: Notifications,
    pub suppress_everyone: bool,
    pub suppress_roles: bool,
    pub hide_muted: bool,
    pub show_all: Option<bool>,
    pub local: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationChange {
    Mute(Muting),
    Level(Option<NotifyLevel>),
    HideMuted(bool),
    SuppressEveryone(bool),
    SuppressRoles(bool),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChannelKind {
    #[default]
    Text,
    Voice,
    Category,
    Forum,
    Announcement,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelSettings {
    pub name: String,
    pub topic: String,
    pub slowmode: u32,
    pub nsfw: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ServerFolder {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerListEntry {
    pub folder: Option<ServerFolder>,
    pub servers: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Admin,
    Moderator,
    Member,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ServerTag {
    pub text: Arc<str>,
    pub badge: Option<Arc<str>>,
    pub guild: Option<NonZeroU64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Nameplate {
    pub picture: Arc<str>,
    pub colors: Option<[u32; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NameStyle {
    pub font: u8,
    pub effect: u8,
    len: u8,
    colors: [u32; 5],
}

impl NameStyle {
    pub fn new(font: u8, effect: u8, colors: &[u32]) -> Self {
        let len = colors.len().min(5);
        let mut kept = [0; 5];
        kept[..len].copy_from_slice(&colors[..len]);
        Self {
            font,
            effect,
            len: len as u8,
            colors: kept,
        }
    }

    pub fn colors(&self) -> &[u32] {
        &self.colors[..usize::from(self.len)]
    }

    pub fn under_role(self, role: Option<u32>) -> Self {
        match role {
            Some(color) => Self::new(self.font, self.effect, &[color]),
            None => self,
        }
    }
}

#[cfg(feature = "discord")]
impl From<selixyyap_discord::collectibles::Style> for NameStyle {
    fn from(style: selixyyap_discord::collectibles::Style) -> Self {
        Self::new(style.font, style.effect, style.colors())
    }
}

#[cfg(feature = "discord")]
impl From<selixyyap_discord::collectibles::Nameplate> for Nameplate {
    fn from(plate: selixyyap_discord::collectibles::Nameplate) -> Self {
        Self {
            picture: plate.picture,
            colors: plate.colors,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectLayer {
    pub src: String,
    pub x: i32,
    pub y: i32,
    pub start: u32,
    pub duration: u32,
    pub looped: bool,
    pub loop_delay: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EffectAnimation {
    #[default]
    Unspecified,
    Persistent,
    Intermittent,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileEffect {
    pub animation: EffectAnimation,
    pub sku: String,
    pub still: Option<String>,
    pub layers: Vec<EffectLayer>,
}

impl ProfileEffect {
    pub fn pictures(&self) -> impl Iterator<Item = &str> {
        self.still
            .as_deref()
            .into_iter()
            .chain(self.layers.iter().map(|layer| layer.src.as_str()))
    }
}

pub fn is_frame_layer(url: &str) -> bool {
    url.split_once("/collectibles-shop/")
        .is_some_and(|(_, rest)| rest.ends_with("/static") && rest.matches('/').count() == 2)
}

pub fn moving_picture(url: &str) -> Option<String> {
    let (start, end) = url.split_once('?')?;
    let start = start
        .strip_suffix(".png")
        .or_else(|| start.strip_suffix(".webp"))?;
    let hash = start.rsplit('/').next()?;
    hash.starts_with("a_").then(|| format!("{start}.gif?{end}"))
}

pub fn moving_twin(url: &str) -> Option<String> {
    match url.strip_suffix("/static") {
        Some(base) if url.contains("/collectibles-shop/") => Some(format!("{base}/animated")),
        _ => moving_picture(url),
    }
}

pub const EFFECT_PICTURE: &str = "#effect";

#[cfg(feature = "discord")]
impl From<&selixyyap_discord::profile_effect::Effect> for ProfileEffect {
    fn from(effect: &selixyyap_discord::profile_effect::Effect) -> Self {
        let marked = |src: &str| format!("{src}{EFFECT_PICTURE}");
        use selixyyap_discord::profile_effect::Animation;
        Self {
            animation: match effect.animation {
                Animation::Unspecified => EffectAnimation::Unspecified,
                Animation::Persistent => EffectAnimation::Persistent,
                Animation::Intermittent => EffectAnimation::Intermittent,
            },
            sku: effect.sku.clone(),
            still: effect.still.as_deref().map(marked),
            layers: effect
                .layers
                .iter()
                .map(|layer| EffectLayer {
                    src: marked(&layer.src),
                    x: layer.x,
                    y: layer.y,
                    start: layer.start,
                    duration: layer.duration,
                    looped: layer.looped,
                    loop_delay: layer.loop_delay,
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub handle: String,
    pub avatar: Option<String>,
    pub decoration: Option<Arc<str>>,
    pub style: Option<Arc<NameStyle>>,
    pub color: Option<u32>,
    pub effect: Option<String>,
    pub frame: Option<Arc<ProfileFrame>>,
    pub theme: Option<[u32; 2]>,
    pub premium_type: Option<u8>,
    pub private: bool,
    pub banner: Option<String>,
    pub accent: Option<u32>,
    pub pronouns: String,
    pub bio: String,
    pub last_seen: String,
    pub presence: Option<Presence>,
    pub activity: Option<String>,
    pub activities: Activities,
    pub roles: Vec<ProfileRole>,
    pub created: Option<String>,
    pub joined: Option<String>,
    pub server_name: String,
    pub server_icon: Option<String>,
    pub servers: Vec<ProfileServer>,
    pub friends: Vec<ProfileFriend>,
    pub tag: Option<ServerTag>,
    pub badges: Vec<ProfileBadge>,
    pub bio_emoji: Vec<CustomEmoji>,
    pub note: String,
    pub connections: Vec<ProfileConnection>,
    pub widgets: Vec<ProfileWidget>,
    pub wishlist_place: Option<WishlistPlace>,
    pub wishlist: Wishlist,
    pub board_asked: bool,
    pub board_named: bool,
    pub recent: Vec<RecentActivity>,
    pub recent_asked: bool,
    pub recent_came: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileFrame {
    pub layers: Vec<ProfileFrameLayer>,
    pub inner_width: u32,
    pub overflow_top: u32,
    pub overflow_bottom: u32,
    pub overflow_horizontal: u32,
}

#[cfg(feature = "discord")]
impl From<&selixyyap_discord::profile::Frame> for ProfileFrame {
    fn from(frame: &selixyyap_discord::profile::Frame) -> Self {
        Self {
            layers: frame.layers.iter().map(Into::into).collect(),
            inner_width: frame.inner_width,
            overflow_top: frame.overflow_top,
            overflow_bottom: frame.overflow_bottom,
            overflow_horizontal: frame.overflow_horizontal,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileFrameLayer {
    pub src: String,
    pub kind: String,
    pub anchor: String,
    pub front: bool,
}

#[cfg(feature = "discord")]
impl From<&selixyyap_discord::profile::FrameLayer> for ProfileFrameLayer {
    fn from(layer: &selixyyap_discord::profile::FrameLayer) -> Self {
        Self {
            src: layer.src.clone(),
            kind: layer.kind.clone(),
            anchor: layer.anchor.clone(),
            front: layer.front,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentActivity {
    pub title: String,
    pub subtitle: String,
    pub picture: Option<String>,
    pub music: bool,
    pub at: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileWidget {
    pub title: String,
    pub application: Option<String>,
    pub games: Vec<ProfileGame>,
    pub lists_games: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileGame {
    pub cover: Option<String>,
    pub tags: Vec<String>,
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub comment: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WishlistPlace {
    pub id: String,
    pub private: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WishlistItem {
    pub name: String,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Wishlist {
    #[default]
    Unasked,
    Loading,
    Loaded(Vec<WishlistItem>),
    Hidden,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileConnection {
    pub kind: String,
    pub name: String,
    pub verified: bool,
    pub url: Option<String>,
    pub since: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileBadge {
    pub description: String,
    pub icon: String,
    pub link: Option<String>,
    pub level: Option<ProfileBadgeLevel>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileBadgeLevel {
    pub kind: Option<String>,
    pub title: String,
    pub progress: String,
    pub picture: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileServer {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub banner: Option<String>,
    pub members: Option<u64>,
    pub channels: usize,
    pub nick: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileFriend {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileRole {
    pub name: String,
    pub color: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMember {
    pub id: String,
    pub bot: bool,
    pub verified_app: bool,
    pub name: String,
    pub username: Option<String>,
    pub role: Role,
    pub avatar: Option<String>,
    pub decoration: Option<Arc<str>>,
    pub nameplate: Option<Nameplate>,
    pub style: Option<Arc<NameStyle>>,
    pub group: Option<String>,
    pub group_icon: Option<Arc<str>>,
    pub role_icon: Option<Arc<str>>,
    pub presence: Option<Presence>,
    pub color: Option<u32>,
    pub activity: Option<String>,
    pub activities: Activities,
    pub roles: Arc<[String]>,
    pub timed_out_until: Option<u64>,
    pub tag: Option<ServerTag>,
    pub boosting_since: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contact {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub detail: String,
    pub discord: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionGroup {
    pub name: String,
    pub mention: String,
    pub color: Option<u32>,
    pub channel: bool,
    pub voice: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Presence {
    Online,
    Mobile,
    Idle,
    DoNotDisturb,
    Offline,
}

pub struct RoomIndex {
    pub rooms: Vec<ChatRoom>,
    pub servers: Vec<ChatServer>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Delivery {
    #[default]
    Sent,
    Sending,
    Waiting,
    Failed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Receipt {
    #[default]
    None,
    Sending,
    Sent,
    Delivered,
    Read,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub author: String,
    pub avatar: Option<String>,
    pub body: String,
    pub item: Option<String>,
    pub color: Option<u32>,
    pub tag: Option<ServerTag>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsedCommand {
    pub user: String,
    pub sender: String,
    pub avatar: Option<String>,
    pub color: Option<u32>,
    pub name: String,
    pub slash: Option<String>,
    pub target: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThreadLink {
    pub room: String,
    pub name: String,
    pub messages: Option<u64>,
    pub archived: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ListedThread {
    pub room: String,
    pub name: String,
    pub private: bool,
    pub joined: bool,
    pub archived: bool,
    pub last: u64,
    pub active_ms: u64,
    pub owner: Option<ThreadPerson>,
    pub recent: Option<RecentMessage>,
    pub members: u32,
    pub member_avatars: Vec<String>,
    pub tags: Vec<String>,
    pub pinned: bool,
    pub replies: u64,
    pub opened: bool,
    pub unread: bool,
    pub created_ms: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct PostStarter {
    pub author: ThreadPerson,
    pub text: String,
    pub reaction: Option<(ShownEmoji, u64)>,
    pub picture: Option<String>,
    pub spoiler: bool,
}

pub type PostStarters = Vec<(String, Option<PostStarter>)>;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShownEmoji {
    pub text: String,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ForumTag {
    pub id: String,
    pub name: String,
    pub emoji: Option<ShownEmoji>,
    pub moderated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ThreadPerson {
    pub name: String,
    pub avatar: String,
    pub color: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct RecentMessage {
    pub author: ThreadPerson,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomEmoji {
    pub text: String,
    pub id: String,
    pub animated: bool,
    pub usable: bool,
    pub picture: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchHit {
    pub room: String,
    pub message: ChatMessage,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Topic {
    pub body: String,
    pub mentions: Vec<crate::mention::Mentioned>,
    pub emoji: Vec<CustomEmoji>,
}

pub const EMOJI_PICTURE_SIZE: u32 = 64;

#[cfg(feature = "discord")]
pub fn emoji_picture_by_id(id: &str) -> String {
    selixyyap_discord::ready::custom_emoji(id, false, EMOJI_PICTURE_SIZE)
}

#[cfg(feature = "discord")]
pub fn emoji_picture_of(key: &str) -> Option<String> {
    let (_, id) = key.split_once(':')?;
    Some(emoji_picture_by_id(id))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmojiSet {
    pub id: String,
    pub server: String,
    pub icon: Option<String>,
    pub emoji: Vec<CustomEmoji>,
}

pub fn wire_emoji(text: &str, usable: &[CustomEmoji]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut code = false;
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        if next == '`' {
            code = !code;
        }
        if !code
            && next == ':'
            && !out.ends_with('<')
            && !out.ends_with("<a")
            && let Some(end) = rest[1..].find(':')
            && let name = &rest[1..1 + end]
            && name.len() >= 2
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && let Some(emoji) = usable
                .iter()
                .find(|emoji| emoji.text[1..emoji.text.len() - 1] == *name)
        {
            let animated = if emoji.animated { "a" } else { "" };
            let _ = write!(out, "<{animated}:{name}:{}>", emoji.id);
            rest = &rest[end + 2..];
            continue;
        }
        out.push(next);
        rest = &rest[next.len_utf8()..];
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reaction {
    pub key: String,
    pub count: usize,
    pub mine: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reactor {
    pub id: String,
    pub name: String,
    pub username: String,
    pub avatar: String,
    pub me: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Pixels,
    pub animation: Option<Animation>,
}

pub struct Pixels(Box<dyn PixelBuffer>);

pub trait PixelBuffer: std::any::Any + Send + Sync {
    fn bytes(&self) -> &[u8];
}

impl PixelBuffer for Vec<u8> {
    fn bytes(&self) -> &[u8] {
        self
    }
}

pub type MakePixels = fn(u32, u32, &[u8]) -> Box<dyn PixelBuffer>;

static MAKE_PIXELS: std::sync::OnceLock<MakePixels> = std::sync::OnceLock::new();

pub type MovingFrames =
    fn(AnimationReader, AnimationFormat, u32, u32) -> Box<dyn Iterator<Item = Vec<u8>>>;
pub type VideoPictures = fn(&[u8], u32, u32, Option<&std::path::Path>) -> Option<Option<Picture>>;

static MOVING_FRAMES: std::sync::OnceLock<MovingFrames> = std::sync::OnceLock::new();
static VIDEO_PICTURES: std::sync::OnceLock<VideoPictures> = std::sync::OnceLock::new();

pub fn set_moving_pictures(frames: MovingFrames, videos: VideoPictures) {
    let _ = MOVING_FRAMES.set(frames);
    let _ = VIDEO_PICTURES.set(videos);
}

impl Pixels {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        match MAKE_PIXELS.get() {
            Some(make) => Self(make(width, height, &rgba)),
            None => Self(Box::new(rgba)),
        }
    }

    pub fn buffer<T: PixelBuffer>(&self) -> Option<&T> {
        (self.0.as_ref() as &dyn std::any::Any).downcast_ref()
    }
}

impl Default for Pixels {
    fn default() -> Self {
        Self(Box::new(Vec::new()))
    }
}

impl std::ops::Deref for Pixels {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.0.bytes()
    }
}

impl std::fmt::Debug for Pixels {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Pixels({} bytes)", self.len())
    }
}

impl PartialEq for Pixels {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl Eq for Pixels {}

#[derive(Debug, PartialEq, Eq)]
pub struct Animation {
    pub delays: Vec<u32>,
    pub plays: u32,
    pub file: AnimationFile,
    pub format: AnimationFormat,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AnimationFile {
    Memory(Arc<[u8]>),
    Disk(PathBuf),
    #[cfg(feature = "discord")]
    Kept(selixyyap_discord::cache::KeptPicture),
}

impl AnimationFile {
    fn of(data: &[u8], kept: Option<&std::path::Path>) -> Self {
        kept.map_or_else(
            || Self::Memory(Arc::from(data)),
            |file| Self::Disk(file.to_owned()),
        )
    }

    fn open(&self) -> Option<AnimationReader> {
        match self {
            Self::Memory(data) => Some(AnimationReader::Memory(std::io::Cursor::new(data.clone()))),
            Self::Disk(path) => std::fs::File::open(path)
                .inspect_err(|error| tracing::debug!(%error, "could not read an animation"))
                .ok()
                .map(|file| AnimationReader::Disk(std::io::BufReader::new(file))),
            #[cfg(feature = "discord")]
            Self::Kept(kept) => kept
                .open()
                .inspect_err(|error| tracing::debug!(%error, "could not read an animation"))
                .ok()
                .map(|file| AnimationReader::Kept(std::io::BufReader::new(file))),
        }
    }
}

pub enum AnimationReader {
    Memory(std::io::Cursor<Arc<[u8]>>),
    Disk(std::io::BufReader<std::fs::File>),
    #[cfg(feature = "discord")]
    Kept(std::io::BufReader<selixyyap_discord::cache::KeptReader>),
}

impl std::io::Read for AnimationReader {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::Memory(reader) => reader.read(buffer),
            Self::Disk(reader) => reader.read(buffer),
            #[cfg(feature = "discord")]
            Self::Kept(reader) => reader.read(buffer),
        }
    }
}

impl std::io::BufRead for AnimationReader {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        match self {
            Self::Memory(reader) => reader.fill_buf(),
            Self::Disk(reader) => reader.fill_buf(),
            #[cfg(feature = "discord")]
            Self::Kept(reader) => reader.fill_buf(),
        }
    }

    fn consume(&mut self, amount: usize) {
        match self {
            Self::Memory(reader) => reader.consume(amount),
            Self::Disk(reader) => reader.consume(amount),
            #[cfg(feature = "discord")]
            Self::Kept(reader) => reader.consume(amount),
        }
    }
}

impl std::io::Seek for AnimationReader {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        match self {
            Self::Memory(reader) => reader.seek(to),
            Self::Disk(reader) => reader.seek(to),
            #[cfg(feature = "discord")]
            Self::Kept(reader) => reader.seek(to),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationFormat {
    Gif,
    Png,
    WebP,
    #[cfg(feature = "discord")]
    Video,
    #[cfg(feature = "discord")]
    Lottie,
}

impl Picture {
    pub fn frames(&self) -> Box<dyn Iterator<Item = Vec<u8>>> {
        let Some(animation) = &self.animation else {
            return Box::new(std::iter::empty());
        };
        let (width, height) = (self.width, self.height);
        let Some(file) = animation.file.open() else {
            return Box::new(std::iter::empty());
        };
        let frames: Box<dyn Iterator<Item = Vec<u8>>> = match animation.format {
            #[cfg(feature = "discord")]
            format @ (AnimationFormat::Lottie | AnimationFormat::Video) => match MOVING_FRAMES.get() {
                Some(moving) => moving(file, format, width, height),
                None => Box::new(std::iter::empty()),
            },
            format => match image_frames(file, format) {
                Some((_, frames)) => Box::new(
                    frames
                        .map_while(Result::ok)
                        .map(move |frame| shrink(frame.into_buffer(), width, height)),
                ),
                None => Box::new(std::iter::empty()),
            },
        };
        Box::new(frames.take(animation.delays.len()))
    }

    #[cfg(feature = "discord")]
    pub fn read_from(&mut self, kept: selixyyap_discord::cache::KeptPicture) {
        let Some(animation) = &mut self.animation else {
            return;
        };
        let AnimationFile::Memory(data) = &animation.file else {
            return;
        };
        if kept.length() == Some(data.len() as u64) {
            animation.file = AnimationFile::Kept(kept);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fetch {
    #[default]
    Done,
    Wanted,
    Locked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attachment {
    pub id: Option<Arc<str>>,
    pub name: String,
    pub size: Option<u64>,
    pub image: bool,
    pub dimensions: Option<(u32, u32)>,
    pub preview: Option<Arc<Picture>>,
    pub preview_failed: bool,
    pub fetch: Fetch,
    pub placement: Placement,
    pub spoiler: bool,
    pub video: bool,
    pub gif: Option<Gif>,
    pub url: Option<Arc<str>>,
    pub description: Option<String>,
    pub text: crate::text_preview::TextState,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VideoCommand {
    Play,
    Pause,
    Seek(u64),
    Size {
        width: u32,
        height: u32,
    },
    Mute(bool),
    Volume(f32),
    Stop,
}

#[derive(Clone, Debug)]
pub struct Video {
    pub room: String,
    pub item: String,
    pub index: usize,
    pub frames: Option<Arc<selixyyap_media::frames::Frames>>,
    pub duration_ms: Option<u64>,
    pub size: Option<(u32, u32)>,
    pub loading: bool,
    pub playing: bool,
    pub ended: bool,
    pub sound: bool,
    pub muted: bool,
    pub volume: f32,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoiceMessage {
    pub duration_ms: u64,
    pub waveform: Arc<[u8]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoicePlayback {
    pub room: String,
    pub item: String,
    pub loading: bool,
    pub playing: bool,
    pub position_ms: u64,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceTuning {
    pub speed: f32,
    pub volume: f32,
    pub muted: bool,
}

impl Default for VoiceTuning {
    fn default() -> Self {
        Self {
            speed: 1.0,
            volume: 1.0,
            muted: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    #[default]
    Message,
    Embed(usize),
    Thumbnail(usize),
    Sticker,
    Component(usize),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Embed {
    pub color: Option<u32>,
    pub provider: String,
    pub author: String,
    pub title: String,
    pub url: String,
    pub description: String,
    pub description_mentions: Vec<crate::mention::Mentioned>,
    pub fields: Vec<EmbedField>,
    pub footer: String,
    pub video: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbedField {
    pub name: String,
    pub value: String,
    pub value_mentions: Vec<crate::mention::Mentioned>,
    pub inline: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Card {
    pub framed: bool,
    pub color: Option<u32>,
    pub rows: Vec<CardRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardRow {
    Text {
        text: String,
        beside: Option<Beside>,
    },
    Media(usize),
    Separator {
        divider: bool,
        large: bool,
    },
    Buttons(Vec<CardButton>),
    Select {
        text: String,
        disabled: bool,
        kind: u64,
        custom_id: String,
        options: Vec<CardOption>,
        defaults: Vec<String>,
        channel_types: Vec<u64>,
        min_values: u64,
        max_values: u64,
    },
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beside {
    Thumbnail(usize),
    Button(CardButton),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardButton {
    pub label: String,
    pub emoji: Option<String>,
    pub style: ButtonStyle,
    pub url: Option<String>,
    pub custom_id: Option<String>,
    pub sku_id: Option<String>,
    pub disabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardOption {
    pub label: String,
    pub value: String,
    pub description: Option<String>,
    pub default: bool,
    pub emoji: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Success,
    Danger,
    Link,
    Premium,
}

pub const CLYDE_AVATAR: &str = "fetched:avatars/clyde";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatMessage {
    pub id: String,
    pub item: String,
    pub application_id: Option<String>,
    pub interaction: Option<String>,
    pub used: Option<UsedCommand>,
    pub flags: u64,
    pub author: String,
    pub sender: String,
    pub spoilers: bool,
    pub avatar: Option<String>,
    pub decoration: Option<Arc<str>>,
    pub style: Option<Arc<NameStyle>>,
    pub color: Option<u32>,
    pub bot: bool,
    pub verified_app: bool,
    pub tag: Option<ServerTag>,
    pub forwarded: bool,
    pub new_member: bool,
    pub body: String,
    pub source: Option<Box<str>>,
    pub formatted: bool,
    pub time: String,
    pub timestamp: u64,
    pub own: bool,
    pub edited: bool,
    pub deleted: bool,
    pub blocked: bool,
    pub mentions_me: bool,
    pub replies_to_me: bool,
    pub delivery: Delivery,
    pub receipt: Receipt,
    pub reply: Option<Reply>,
    pub reactions: Vec<Reaction>,
    pub attachments: Vec<Attachment>,
    pub embeds: Vec<Embed>,
    pub cards: Vec<Card>,
    pub mentions: Vec<crate::mention::Mentioned>,
    pub emoji: Vec<CustomEmoji>,
    pub can_reply: bool,
    pub can_edit: bool,
    pub can_delete: bool,
    pub can_react: bool,
    pub can_forward: bool,
    pub pinned: bool,
    pub can_pin: bool,
    pub thread: Option<ThreadLink>,
    pub poll: Option<Poll>,
    pub voice: Option<VoiceMessage>,
    pub notice: Option<Notice>,
    pub upload: Option<Uploading>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Uploading {
    pub sent: u64,
    pub total: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    Pinned(Option<String>),
    Joined,
    ThreadStarted,
    Call,
    PollResult(PollOutcome),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PollOutcome {
    pub question: String,
    pub item: Option<String>,
    pub card: Option<PollCard>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PollCard {
    Victor {
        text: String,
        percent: u64,
        emoji: Option<String>,
    },
    Tie(u64),
    NoVotes,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Poll {
    pub question: String,
    pub answers: Vec<PollAnswer>,
    pub expiry: Option<u64>,
    pub finalized: bool,
    pub multiselect: bool,
    pub can_end: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PollAnswer {
    pub id: u64,
    pub text: String,
    pub emoji: Option<String>,
    pub votes: usize,
    pub mine: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewPoll {
    pub question: String,
    pub answers: Vec<NewPollAnswer>,
    pub hours: u32,
    pub multiselect: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewPollAnswer {
    pub text: String,
    pub emoji: Option<String>,
}

impl Poll {
    pub fn closed(&self, now: u64) -> bool {
        self.finalized || self.expiry.is_some_and(|expiry| expiry <= now)
    }

    pub fn voted(&self) -> bool {
        self.answers.iter().any(|answer| answer.mine)
    }
}

impl ChatMessage {
    pub fn highlighted(&self, new: bool) -> bool {
        self.mentions_me || (self.replies_to_me && new)
    }
}

pub fn first_new(messages: &[Arc<ChatMessage>], seen: Option<&str>) -> usize {
    let Some(seen) = seen else {
        return messages.len();
    };
    match crate::discord_ids::item_order(seen) {
        Some(seen) => messages.iter().position(|message| {
            crate::discord_ids::item_order(&message.item).is_some_and(|order| order > seen)
        }),
        None => messages
            .iter()
            .position(|message| message.item == seen)
            .map(|at| at + 1),
    }
    .unwrap_or(messages.len())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum History {
    Loaded { start: bool, present: bool },
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Earlier,
    Later,
    Around,
    Kept,
    Latest,
}

pub enum Start {
    Restore,
    Switch(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SendOptions {
    pub quiet_reply: bool,
    pub silent: bool,
}

#[derive(Clone)]
pub enum Command {
    Voice(voice::Command),
    Discord(DiscordCommand),
    Bridge(crate::bridges::BridgeCommand),
    Open(String),
    Aside(Option<String>),
    CloseRoom,
    Send {
        room: String,
        body: String,
        reply: Option<String>,
        options: SendOptions,
        files: Vec<OutgoingFile>,
    },
    Edit {
        room: String,
        item: String,
        body: String,
    },
    Forward {
        room: String,
        item: String,
        target: String,
        note: Option<String>,
        silent: bool,
    },
    React {
        room: String,
        item: String,
        key: String,
    },
    Reactors {
        room: String,
        item: String,
        key: String,
        after: Option<String>,
        limit: u32,
    },
    Vote {
        room: String,
        item: String,
        answers: Vec<u64>,
    },
    SendPoll {
        room: String,
        poll: NewPoll,
    },
    EndPoll {
        room: String,
        item: String,
    },
    Voters {
        room: String,
        item: String,
        answer: u64,
        after: Option<String>,
        limit: u32,
    },
    RemoveReactor {
        room: String,
        item: String,
        key: String,
        user: String,
    },
    Delete {
        room: String,
        item: String,
    },
    Pin {
        room: String,
        item: String,
        pinned: bool,
    },
    Retry {
        room: String,
        item: String,
    },
    Cancel {
        room: String,
        item: String,
    },
    SaveAttachment {
        room: String,
        item: String,
        index: usize,
        path: PathBuf,
    },
    CopyAttachment {
        room: String,
        item: String,
        index: usize,
    },
    ViewImage {
        room: String,
        item: String,
        index: usize,
    },
    PlayVideo {
        room: String,
        item: String,
        index: usize,
        width: u32,
        height: u32,
        speakers: Option<String>,
    },
    Video(VideoCommand),
    PlayVoiceMessage {
        room: String,
        item: String,
        speakers: Option<String>,
        tuning: VoiceTuning,
    },
    MoveVoiceMessage {
        room: String,
        item: String,
        at_ms: u64,
        speakers: Option<String>,
        tuning: VoiceTuning,
    },
    PauseVoiceMessage,
    TuneVoiceMessage(VoiceTuning),
    FindPeople {
        query: String,
    },
    StartDm {
        id: String,
        discord: bool,
    },
    Typing {
        room: String,
        typing: bool,
    },
    MarkRead {
        room: String,
        sync: bool,
    },
    SaveDraft {
        room: String,
        body: String,
    },
    Earlier(String),
    Later(String),
    Around {
        room: String,
        item: String,
    },
    Present(String),
    VisibleMessages {
        room: String,
        items: Vec<String>,
        at_end: bool,
    },
    Logout,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gif {
    pub id: Option<String>,
    pub url: String,
    pub src: String,
    pub gif_src: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GifCategory {
    pub name: String,
    pub src: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sticker {
    pub id: String,
    pub name: String,
    pub format: u64,
    pub picture: String,
    pub usable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StickerCollection {
    pub id: String,
    pub name: String,
    pub stickers: Vec<Sticker>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlaceUses {
    pub total: u32,
    pub recent: Vec<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscordEmojis {
    pub favorites: Option<Vec<String>>,
    pub used: Option<Vec<(String, PlaceUses)>>,
    pub reactions: Option<Vec<(String, PlaceUses)>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FavoriteGif {
    pub url: String,
    pub src: String,
    pub video: bool,
    pub width: u32,
    pub height: u32,
    pub order: u32,
}

impl FavoriteGif {
    pub fn of(gif: &Gif, kept: &[Self]) -> Self {
        let video_src = gif.src.ends_with(".mp4") || gif.src.ends_with(".webm");
        let src = if video_src && !gif.gif_src.is_empty() && gif.gif_src != gif.src {
            gif.gif_src.clone()
        } else {
            gif.src.clone()
        };
        let image = [".webp", ".avif", ".gif"]
            .iter()
            .any(|extension| src.ends_with(extension));
        Self {
            url: gif.url.clone(),
            video: !image && video_src,
            src,
            width: gif.width,
            height: gif.height,
            order: kept.iter().map(|kept| kept.order).max().unwrap_or(0) + 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvitePreview {
    pub code: String,
    pub server: String,
    pub name: String,
    pub icon: Option<String>,
    pub room: String,
    pub channel: String,
    pub channel_type: u64,
    pub voice: bool,
    pub members: Option<u64>,
    pub online: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerPreview {
    pub online: Option<u64>,
    pub discoverable: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagServer {
    pub name: String,
    pub icon: Option<String>,
    pub description: String,
    pub members: Option<u64>,
    pub online: Option<u64>,
    pub created_ms: u64,
}

pub type TagServerAnswer = Result<Option<TagServer>, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinedServer {
    pub server: String,
    pub room: String,
    pub form: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventPreview {
    pub event: String,
    pub guild: String,
    pub name: String,
    pub description: Option<String>,
    pub starts_at: u64,
    pub ends_at: Option<u64>,
    pub room: Option<String>,
    pub location: Option<String>,
    pub creator: Option<String>,
    pub interested_count: Option<u64>,
    pub active: bool,
    pub over: bool,
    pub interested: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GiftPreview {
    pub name: String,
    pub plan: Option<String>,
    pub gifter: Option<String>,
    pub redeemed: bool,
    pub spent: bool,
    pub in_discord: bool,
}

impl GiftPreview {
    pub fn redeemable(&self) -> bool {
        !self.redeemed && !self.spent && !self.in_discord
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthGuild {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub can_add: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthPreview {
    pub query: String,
    pub name: String,
    pub about: Option<String>,
    pub icon: Option<String>,
    pub bot: Option<String>,
    pub wants: Vec<&'static str>,
    pub permissions: Option<u64>,
    pub controls_client: bool,
    pub authorized: bool,
    pub redirect: Option<String>,
    pub guild_install: bool,
    pub guild_locked: bool,
    pub wanted_guild: Option<String>,
    pub guilds: Vec<OAuthGuild>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Interaction {
    Component {
        nonce: String,
        guild: Option<String>,
        channel: String,
        message: String,
        message_flags: u64,
        application: String,
        component_type: u64,
        custom_id: String,
        values: Option<Vec<String>>,
    },
    Modal {
        nonce: String,
        guild: Option<String>,
        channel: String,
        application: String,
        id: String,
        custom_id: String,
        components: serde_json::Value,
        files: Vec<PathBuf>,
    },
}

impl Interaction {
    pub fn nonce(&self) -> &str {
        match self {
            Self::Component { nonce, .. } | Self::Modal { nonce, .. } => nonce,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CommandRun {
    pub nonce: String,
    pub room: String,
    pub application: String,
    pub command: Arc<serde_json::Value>,
    pub options: serde_json::Value,
    pub target: Option<String>,
    pub files: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedAccount {
    pub id: String,
    pub name: String,
    pub avatar: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountLogin {
    Checking,
    Valid,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SavedAccountsCommand {
    Check,
    Forget(String),
}

#[derive(Clone)]
pub enum DiscordCommand {
    Reconnect,
    ActivityFeed,
    ActivityPeople {
        room: String,
        users: Vec<Arc<str>>,
    },
    PrefetchPictures(Vec<String>),
    PrefetchHistory(String),
    Interact(Box<Interaction>),
    CommandIndex {
        room: String,
    },
    RunCommand(Box<CommandRun>),
    Autocomplete(Box<CommandRun>),
    DismissEphemeral {
        room: String,
        item: String,
    },
    GifCategories,
    PrefetchFavorites(Vec<String>),
    Gifs(Option<String>),
    GifSuggestions(String),
    GifPicked {
        id: String,
        query: String,
    },
    FavoriteGifs,
    PlacesUsed,
    SetFavoriteGifs(Vec<FavoriteGif>),
    SetFavoriteEmojis(Vec<String>),
    GifPicture {
        url: String,
        width: u32,
        height: u32,
        favorite: bool,
    },
    StickerPacks,
    StickerPicture {
        url: String,
    },
    SendSticker {
        room: String,
        id: String,
    },
    RoleMembers {
        room: String,
        role: String,
    },
    SearchMembers {
        room: String,
        query: String,
    },
    AnswerRequest {
        room: String,
        accept: bool,
    },
    DeclineCall {
        room: String,
    },
    Friend {
        user: String,
        add: bool,
    },
    AddFriend {
        username: String,
    },
    Relationship {
        user: String,
        change: RelationshipChange,
        location: &'static str,
    },
    Note {
        user: String,
    },
    SetNote {
        user: String,
        note: String,
    },
    SetNickname {
        user: String,
        nickname: String,
    },
    OpenThread {
        room: String,
        beside: bool,
    },
    CloseDm {
        room: String,
    },
    Pins {
        room: String,
    },
    Threads {
        room: String,
        query: Option<String>,
        offset: u32,
    },
    CloseThreads,
    ViewForum {
        room: String,
    },
    Posts {
        room: String,
        posts: Vec<String>,
    },
    StartThread {
        room: String,
        message: Option<String>,
        name: String,
        private: bool,
        location: &'static str,
    },
    PostInForum {
        room: String,
        title: String,
        tags: Vec<String>,
        body: String,
        files: Vec<OutgoingFile>,
    },
    Search {
        place: String,
        query: String,
        offset: u32,
    },
    RecentMentions,
    DeleteMention {
        item: String,
    },
    AddToGroup {
        room: Option<String>,
        users: Vec<String>,
    },
    Mute {
        room: String,
        muting: Muting,
    },
    Notifications {
        place: String,
        change: NotificationChange,
    },
    MarkUnread {
        room: String,
        last: u64,
        mentions: u64,
        sync: bool,
    },
    JoinThread {
        room: String,
        join: bool,
        location: &'static str,
    },
    SetServerList {
        entries: Vec<ServerListEntry>,
    },
    MoveChannels {
        server: String,
        placements: Vec<ChannelPlacement>,
        lock: Option<String>,
    },
    PinChannel {
        room: String,
        flags: u64,
    },
    FollowChannel {
        room: String,
        flags: u64,
    },
    ShowAllChannels {
        server: String,
        flags: u64,
        follow: Vec<(String, u64)>,
    },
    CreateInvite {
        room: String,
        max_age: u32,
        max_uses: u32,
    },
    SendInvite {
        user: String,
        room: String,
    },
    ResolveInvite {
        code: String,
        typed: Option<String>,
    },
    JoinServer {
        preview: Box<InvitePreview>,
        from_link: bool,
    },
    CreateServer {
        name: String,
        template: Option<String>,
        icon: Option<PathBuf>,
    },
    ResolveEvent {
        guild: String,
        event: String,
    },
    CreateEvent {
        guild: String,
        name: String,
        location: String,
        starts_ms: u64,
        ends_ms: u64,
    },
    SetEventInterest {
        preview: Box<EventPreview>,
        interested: bool,
    },
    ResolveGift {
        code: String,
    },
    RedeemGift {
        code: String,
        room: Option<String>,
    },
    ResolveOAuth {
        query: String,
    },
    AuthorizeOAuth {
        query: String,
        guild: Option<String>,
    },
    CreateChannel {
        server: String,
        kind: ChannelKind,
        parent: Option<String>,
        copy_of: Option<String>,
        settings: Box<ChannelSettings>,
        private: bool,
    },
    ChannelSettings {
        room: String,
    },
    EditChannel {
        room: String,
        kind: ChannelKind,
        settings: Box<ChannelSettings>,
    },
    DeleteChannel {
        room: String,
    },
    ChangeOverwrites {
        room: String,
        change: OverwriteChange,
    },
    OverwriteNames {
        room: String,
        members: Vec<String>,
    },
    LeaveServer {
        server: String,
    },
    LeaveGroup {
        room: String,
        silent: bool,
    },
    DeleteServer {
        server: String,
    },
    TransferServer {
        server: String,
        user: String,
        code: Option<String>,
    },
    SendServerPincode {
        server: String,
    },
    SetCustomStatus(Option<CustomStatus>),
    SetStatus(String),
    SetStatusUntil {
        status: String,
        until_ms: u64,
    },
    ShowGame(bool),
    #[cfg(feature = "discord")]
    Display(selixyyap_discord::display_settings::Edit),
    StreamPreviews(bool),
    DeveloperMode(bool),
    CountDevices,
    ReadStanding,
    ReadEmails,
    SetEmails(Vec<(String, bool)>),
    #[cfg(feature = "discord")]
    Privacy(selixyyap_discord::privacy::Change),
    SoundboardVolume(f32),
    AfkTimeout(u64),
    #[cfg(feature = "discord")]
    SetClientTheme {
        standard: selixyyap_discord::client_theme::Standard,
        client: Option<selixyyap_discord::client_theme::ClientTheme>,
    },
    SoundCatalog,
    SetJoinSound {
        server: Option<String>,
        sound: Option<(String, Option<String>)>,
    },
    Inactive {
        since: Option<u64>,
        show_idle: bool,
    },
    Start,
    Unlink,
    SwitchAccount(Option<String>),
    ForgetAccount(String),
    NameAccount {
        name: String,
        avatar: Option<String>,
    },
    Member {
        server: String,
        user: String,
        change: MemberChange,
    },
    Profile {
        room: String,
        user: String,
        effect: bool,
        frame: bool,
    },
    Pictures(Vec<String>),
    CancelPictures(Vec<String>),
    Wishlist {
        id: String,
    },
    ProfileBoard {
        user: String,
        widgets: Vec<ProfileWidget>,
    },
    ProfileRecent {
        user: String,
    },
    OwnProfile {
        server: Option<String>,
    },
    ProfilePicture {
        kind: ProfilePicture,
        path: PathBuf,
    },
    SaveProfile {
        server: Option<String>,
        change: Box<ProfileChange>,
    },
    FinishMfa {
        id: u64,
        method: MfaMethod,
        code: String,
    },
    TextMfa(u64),
    CancelMfa(u64),
    ServerSettings {
        server: String,
        section: SettingsSection,
    },
    ServerPicture {
        kind: ServerPicture,
        path: PathBuf,
    },
    SaveServerSettings {
        server: String,
        change: Box<ServerSettingsChange>,
    },
    RoleAction {
        server: String,
        action: RoleAction,
    },
    Bans {
        server: String,
        action: BansAction,
    },
    AuditLog {
        server: String,
        query: AuditQuery,
    },
    BoostOffer,
    GiftOffer,
    ServerTemplate {
        server: String,
        action: crate::template::TemplateAction,
    },
    Members {
        server: String,
        query: MembersQuery,
    },
    Invites {
        server: String,
        action: InvitesAction,
    },
    Emoji {
        server: String,
        action: EmojiAction,
    },
    ServerPreview {
        server: String,
    },
    TagServer {
        server: String,
    },
    Stickers {
        server: String,
        action: Box<StickerAction>,
    },
}

#[derive(Clone, Debug)]
pub enum EmojiAction {
    Reload,
    Upload {
        name: String,
        picture: PickedPicture,
    },
    Rename {
        id: String,
        name: String,
    },
    Delete(String),
}

#[derive(Clone, Debug)]
pub enum StickerAction {
    Upload {
        form: StickerForm,
        file: PickedPicture,
    },
    Edit {
        id: String,
        form: StickerForm,
    },
    Delete(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StickerForm {
    pub name: String,
    pub tags: String,
    pub description: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MembersQuery {
    pub text: String,
    pub sort: u8,
    pub after: Option<(u64, String)>,
    pub limit: usize,
}

impl MembersQuery {
    pub fn chunk(&self) -> usize {
        if self.limit == 0 {
            MEMBERS_CHUNK
        } else {
            self.limit
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InvitesAction {
    Reload,
    Revoke(String),
    Pause {
        invites: bool,
        dms: bool,
        hours: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BansAction {
    More(String),
    Search(String),
    Unban(String),
}

#[derive(Clone, Debug)]
pub enum RoleAction {
    Create,
    Duplicate {
        role: Box<RoleChange>,
        name: String,
    },
    Delete(String),
    Members(String),
    FindMembers(String),
    AddMembers {
        role: String,
        members: Vec<String>,
    },
    RemoveMember {
        role: String,
        member: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MfaMethod {
    Passkey,
    App,
    Sms,
    Password,
    Backup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsSection {
    Profile,
    Engagement,
    BoostPerks,
    Emoji,
    Stickers,
    Members,
    Roles,
    Invites,
    Safety,
    AuditLog,
    Bans,
    Template,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerPicture {
    Icon,
    Banner,
    Splash,
    RoleIcon,
    Emoji,
    Sticker,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerSettingsPage {
    Profile(ServerProfile),
    Guild(GuildSettings),
    Roles(ServerRoles),
    Bans(Vec<Ban>),
    Template(Option<crate::template::ServerTemplate>),
    AuditLog(AuditLog),
    Members {
        members: Vec<ListedMember>,
        total: Option<u64>,
    },
    Invites {
        invites: Vec<ServerInvite>,
        settings: GuildSettings,
    },
    Emoji {
        emojis: Vec<ServerEmoji>,
        settings: GuildSettings,
    },
    Stickers {
        stickers: Vec<ServerSticker>,
        settings: GuildSettings,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditLog {
    pub entries: Vec<AuditEntry>,
    pub users: HashMap<String, AuditUser>,
    pub names: HashMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditEntry {
    pub id: String,
    pub action: u16,
    pub target: Option<String>,
    pub user: Option<String>,
    pub reason: Option<String>,
    pub changes: Vec<AuditChange>,
    pub options: serde_json::Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditChange {
    pub key: String,
    pub old: serde_json::Value,
    pub new: serde_json::Value,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditUser {
    pub name: String,
    pub avatar: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditQuery {
    pub before: Option<String>,
    pub user: Option<String>,
    pub action: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ban {
    pub user: RoleMember,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerRoles {
    pub roles: Vec<RoleDetail>,
    pub role_icons: bool,
    pub community: bool,
    pub open: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleDetail {
    pub id: String,
    pub name: String,
    pub permissions: u64,
    pub position: i64,
    pub color: u32,
    pub secondary_color: Option<u32>,
    pub tertiary_color: Option<u32>,
    pub hoist: bool,
    pub mentionable: bool,
    pub managed: Option<RoleManager>,
    pub icon: Option<String>,
    pub unicode_emoji: Option<String>,
    pub members: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoleManager {
    Bot,
    Booster,
    Integration,
}

#[derive(Clone, Debug)]
pub struct RoleChange {
    pub id: String,
    pub name: String,
    pub permissions: u64,
    pub color: u32,
    pub secondary_color: Option<u32>,
    pub tertiary_color: Option<u32>,
    pub hoist: bool,
    pub mentionable: bool,
    pub icon: Option<Option<PickedPicture>>,
    pub unicode_emoji: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChannelOverwrite {
    pub id: String,
    pub member: bool,
    pub allow: u64,
    pub deny: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverwriteChange {
    Put(Vec<ChannelOverwrite>),
    Delete(String),
    Sync(Vec<ChannelOverwrite>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedMember {
    pub person: RoleMember,
    pub roles: Vec<String>,
    pub joined: u64,
    pub timed_out_until: u64,
    pub unusual_dms: bool,
    pub spammer: bool,
    pub quarantined: bool,
    pub joined_by: JoinMethod,
    pub bot: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum JoinMethod {
    #[default]
    Unknown,
    Bot,
    Integration(Option<String>),
    Discovery,
    Hub,
    Invite(String),
    Vanity(String),
    Manual(Option<String>),
    LinkedChannel,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerEmoji {
    pub id: String,
    pub name: String,
    pub animated: bool,
    pub available: bool,
    pub user: Option<RoleMember>,
    pub picture: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerSticker {
    pub id: String,
    pub form: StickerForm,
    pub format: u8,
    pub available: bool,
    pub user_id: Option<String>,
    pub user: Option<RoleMember>,
    pub picture: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerInvite {
    pub code: String,
    pub inviter: Option<RoleMember>,
    pub channel: String,
    pub uses: u64,
    pub max_uses: u64,
    pub expires: Option<u64>,
    pub roles: Vec<String>,
    pub bypass: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleMember {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    pub avatar: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuildSettings {
    pub system_channel: Option<String>,
    pub system_flags: u64,
    pub default_notifications: u8,
    pub afk_channel: Option<String>,
    pub afk_timeout: u32,
    pub banner: Option<String>,
    pub splash: Option<String>,
    pub progress_bar: bool,
    pub premium_tier: u8,
    pub features: Vec<String>,
    pub verification_level: u8,
    pub explicit_content_filter: u8,
    pub mfa_level: u8,
    pub invites_paused_until: Option<u64>,
    pub dms_paused_until: Option<u64>,
    pub extra_emoji_slots: Option<u16>,
}

impl GuildSettings {
    pub fn has(&self, feature: &str) -> bool {
        self.features.iter().any(|known| known == feature)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerProfile {
    pub name: String,
    pub description: String,
    pub icon: Option<String>,
}

#[derive(Clone, Debug)]
pub enum ServerSettingsChange {
    Profile {
        name: Option<String>,
        description: Option<String>,
        icon: Option<Option<PickedPicture>>,
    },
    Guild {
        system_channel: Option<Option<String>>,
        system_flags: Option<u64>,
        default_notifications: Option<u8>,
        afk_channel: Option<Option<String>>,
        afk_timeout: Option<u32>,
        banner: Option<Option<PickedPicture>>,
        splash: Option<Option<PickedPicture>>,
        progress_bar: Option<bool>,
        verification_level: Option<u8>,
        explicit_content_filter: Option<u8>,
    },
    MfaLevel(u8),
    Template {
        code: String,
        name: String,
        description: String,
    },
    Roles {
        positions: Vec<(String, i64)>,
        role: Option<Box<RoleChange>>,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnProfile {
    pub name: String,
    pub pronouns: String,
    pub bio: String,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub accent: Option<u32>,
    pub fallback: Profile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfilePicture {
    Avatar,
    Banner,
}

#[derive(Clone, Debug)]
pub struct PickedPicture {
    pub mime: &'static str,
    pub data: Arc<[u8]>,
    pub preview: Arc<Picture>,
}

#[derive(Clone, Debug, Default)]
pub struct ProfileChange {
    pub name: Option<String>,
    pub pronouns: Option<String>,
    pub bio: Option<String>,
    pub avatar: Option<Option<PickedPicture>>,
    pub banner: Option<Option<PickedPicture>>,
    pub accent: Option<Option<u32>>,
    pub theme: Option<Option<[u32; 2]>>,
    pub name_style: Option<Option<NameStyle>>,
    pub primary_server: Option<Option<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationshipChange {
    Unfriend,
    Block,
    Unblock,
    Ignore,
    Unignore,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MemberChange {
    Nickname(String),
    Role {
        role: String,
        add: bool,
    },
    Timeout {
        until_ms: Option<u64>,
        reason: String,
    },
    Kick {
        reason: String,
    },
    Ban {
        delete_seconds: u32,
        reason: String,
    },
    ServerMute(bool),
    ServerDeafen(bool),
    Move(Option<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Muting {
    Off,
    Minutes(u32),
    Always,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForwardFailure {
    Forward(String),
    Note(String),
}

pub enum Event {
    InteractionModal(serde_json::Value),
    InteractionFailed {
        nonce: String,
        reason: String,
    },
    InteractionSucceeded(String),
    InteractionSettled(String),
    InteractionCreated {
        nonce: String,
        id: String,
    },
    CommandIndex {
        room: String,
        index: Result<Arc<CommandIndex>, String>,
    },
    CommandIndexChanged {
        guild: Option<String>,
    },
    AutocompleteChoices {
        nonce: String,
        choices: serde_json::Value,
    },
    GifCategories(Result<(Vec<GifCategory>, Option<Gif>), String>),
    Gifs {
        query: Option<String>,
        result: Result<Vec<Gif>, String>,
    },
    GifSuggestions {
        query: String,
        terms: Vec<String>,
    },
    FavoriteGifs(Result<Vec<FavoriteGif>, String>),
    KeptFavoriteGifs(Vec<FavoriteGif>),
    PlacesUsed(Result<Vec<(String, PlaceUses)>, String>),
    DiscordEmojis(DiscordEmojis),
    GifPicture {
        url: String,
        picture: Option<Arc<Picture>>,
    },
    StickerPacks(Result<Vec<StickerCollection>, String>),
    KeptStickerPacks(Vec<StickerCollection>),
    StickerPicture {
        url: String,
        picture: Option<Arc<Picture>>,
    },
    StickerSent {
        room: String,
        result: Result<(), String>,
    },
    Voice(voice::State),
    Profile {
        user: String,
        result: Result<Profile, String>,
    },
    BadgeLevels {
        user: String,
        badges: Vec<ProfileBadge>,
    },
    ProfileEffect(Arc<ProfileEffect>),
    ProfileFrame {
        user: String,
        frame: Arc<ProfileFrame>,
    },
    ProfileTheme {
        user: String,
        theme: [u32; 2],
    },
    ActivityFeed(Arc<[FeedEntry]>),
    ActivityFeedDue,
    ActivityPeople {
        room: String,
        people: Arc<[FeedPerson]>,
    },
    Wishlist {
        id: String,
        wishlist: Wishlist,
    },
    ProfileBoard {
        user: String,
        widgets: Vec<ProfileWidget>,
    },
    ProfileRecent {
        user: String,
        recent: Vec<RecentActivity>,
    },
    KeptProfile {
        user: String,
        profile: Profile,
    },
    #[cfg(feature = "discord")]
    Discord(Arc<selixyyap_discord::service::Snapshot>),
    Video(Option<Video>),
    VoiceMessage(Option<VoicePlayback>),
    Image {
        room: String,
        item: String,
        index: usize,
        picture: Result<Arc<Picture>, &'static str>,
    },
    Notify(Notification),
    RoleMembers {
        room: String,
        role: String,
        name: String,
        color: Option<u32>,
        members: Vec<ChatMember>,
    },
    People {
        query: String,
        discord: bool,
        people: Vec<Contact>,
    },
    DmStarted(Result<String, String>),
    ThreadOpened {
        room: String,
        result: Result<(), String>,
    },
    FriendAdded(Result<String, String>),
    Note {
        user: String,
        result: Result<String, String>,
    },
    PersonSaved(Result<(), String>),
    CustomStatusSet(Result<(), String>),
    StatusSet(Result<(), String>),
    ShowGameSet(Result<(), String>),
    DisplaySet(Result<(), String>),
    StreamPreviewsSet(Result<(), String>),
    DeveloperModeSet(Result<(), String>),
    DevicesCounted(usize),
    StandingRead(u32),
    EmailsRead(Vec<(String, bool)>),
    PrivacySet(Result<(), String>),
    SoundboardVolumeSet(Result<(), String>),
    AfkTimeoutSet(Result<(), String>),
    ClientThemeSet(Result<(), String>),
    SoundCatalog(Result<Arc<[crate::voice::SoundGroup]>, String>),
    JoinSoundSet(Result<(), String>),
    DiscordUnlinked,
    DiscordSwitched,
    DiscordAccounts {
        accounts: Vec<SavedAccount>,
        active: Option<String>,
    },
    DiscordAccountChecked {
        id: String,
        valid: bool,
    },
    Pins {
        room: String,
        result: Result<Vec<ChatMessage>, String>,
    },
    ThreadStarted {
        room: String,
        result: Result<String, String>,
    },
    ForumPosted {
        room: String,
        result: Result<String, String>,
    },
    EventCreated {
        result: Result<String, String>,
    },
    Threads {
        room: String,
        query: Option<String>,
        offset: u32,
        result: Result<(Vec<ListedThread>, bool), String>,
        starters: PostStarters,
    },
    Posts {
        room: String,
        result: Result<PostStarters, String>,
    },
    Found {
        place: String,
        query: String,
        offset: u32,
        result: Result<(u32, Vec<SearchHit>), String>,
    },
    Mentions {
        result: Result<Vec<SearchHit>, String>,
    },
    Topic {
        room: String,
        topic: Option<Arc<Topic>>,
    },
    GroupChanged(Result<String, String>),
    ChannelLoaded {
        room: String,
        result: Result<ChannelSettings, String>,
    },
    ChannelSaved(Result<Option<String>, String>),
    OverwritesChanged {
        room: String,
        result: Result<(), String>,
    },
    OverwriteNames {
        room: String,
        members: Vec<RoleMember>,
    },
    OwnProfile {
        server: Option<String>,
        result: Result<OwnProfile, String>,
    },
    ProfilePicture {
        kind: ProfilePicture,
        path: PathBuf,
        result: Result<PickedPicture, String>,
    },
    ProfileSaved {
        server: Option<String>,
        result: Result<(), String>,
    },
    MfaRequired {
        id: u64,
        methods: Vec<MfaMethod>,
    },
    MfaFinished {
        id: u64,
        result: Result<(), String>,
    },
    MfaTexted {
        id: u64,
        result: Result<String, String>,
    },
    ServerSettingsLoaded {
        server: String,
        section: SettingsSection,
        result: Result<ServerSettingsPage, String>,
    },
    ServerPicture {
        kind: ServerPicture,
        path: PathBuf,
        result: Result<PickedPicture, String>,
    },
    ServerSettingsChanged {
        server: String,
        settings: Box<GuildSettings>,
    },
    ServerSettingsSaved {
        server: String,
        result: Result<ServerSettingsPage, String>,
    },
    ServerRoleChanged {
        server: String,
        role: Box<RoleDetail>,
    },
    ServerRoleDeleted {
        server: String,
        role: String,
    },
    BansLoaded {
        server: String,
        searched: bool,
        result: Result<Vec<Ban>, String>,
    },
    BoostOfferLoaded(Result<crate::boost::BoostOffer, String>),
    GiftOfferLoaded(Result<crate::gift::GiftOffer, String>),
    AuditLogLoaded {
        server: String,
        query: AuditQuery,
        result: Result<AuditLog, String>,
    },
    MembersFound {
        server: String,
        query: MembersQuery,
        result: Result<(Vec<ListedMember>, Option<u64>), String>,
    },
    MembersIndexing {
        server: String,
        query: MembersQuery,
    },
    InvitesLoaded {
        server: String,
        result: Result<Vec<ServerInvite>, String>,
    },
    InviteRevoked {
        server: String,
        code: String,
        result: Result<(), String>,
    },
    ServerPaused {
        server: String,
        result: Result<(Option<u64>, Option<u64>), String>,
    },
    ServerPreview {
        server: String,
        result: Result<ServerPreview, String>,
    },
    TagServer {
        server: String,
        result: TagServerAnswer,
    },
    EmojisChanged {
        server: String,
        upload: bool,
        result: Result<(), String>,
        emojis: Option<Vec<ServerEmoji>>,
    },
    StickersChanged {
        server: String,
        form: bool,
        result: Result<(), String>,
        stickers: Option<Vec<ServerSticker>>,
    },
    ServerStickers {
        server: String,
        stickers: Vec<ServerSticker>,
    },
    Unbanned {
        server: String,
        user: String,
        result: Result<(), String>,
    },
    ServerBan {
        server: String,
        ban: Box<Ban>,
        banned: bool,
    },
    RoleHolders {
        server: String,
        role: String,
        result: Result<Vec<RoleMember>, String>,
        count: Option<u64>,
    },
    RoleCandidates {
        server: String,
        query: String,
        members: Vec<RoleMember>,
    },
    Left {
        place: String,
        result: Result<(), String>,
    },
    ServerDeleted {
        server: String,
        result: Result<(), String>,
    },
    ServerTransferred {
        server: String,
        result: Result<(), String>,
    },
    ServerPincodeSent {
        server: String,
        result: Result<(), String>,
    },
    InviteMade {
        room: String,
        result: Result<String, String>,
    },
    InviteSent {
        user: String,
        room: String,
        result: Result<(), String>,
    },
    InviteResolved {
        code: String,
        result: Result<InvitePreview, String>,
    },
    JoinCaptcha {
        code: String,
        page: String,
    },
    ServerJoined {
        code: String,
        result: Result<JoinedServer, String>,
    },
    ServerCreated(Result<JoinedServer, String>),
    EventResolved {
        event: String,
        result: Result<EventPreview, String>,
    },
    EventInterestSet {
        event: String,
        interested: bool,
        result: Result<(), String>,
    },
    GiftResolved {
        code: String,
        result: Result<GiftPreview, String>,
    },
    GiftRedeemed {
        code: String,
        result: Result<(), String>,
    },
    OAuthResolved {
        query: String,
        result: Result<OAuthPreview, String>,
    },
    OAuthAuthorized {
        query: String,
        result: Result<String, String>,
    },
    MentionGroups {
        room: String,
        groups: Vec<MentionGroup>,
    },
    MemberMatches {
        room: String,
        query: String,
        members: Vec<ChatMember>,
    },
    Typing {
        room: String,
        names: Vec<String>,
    },
    Picture {
        url: String,
        picture: Arc<Picture>,
    },
    Connected {
        user: String,
        trusted: bool,
        storage: &'static str,
    },
    Rooms(RoomIndex),
    Bridge(crate::bridges::BridgeEvent),
    Timeline {
        room: String,
        messages: Vec<Arc<ChatMessage>>,
    },
    RoomError {
        room: String,
        message: String,
    },
    VoteRefused {
        reason: Option<String>,
    },
    HistoryLoaded {
        room: String,
        direction: Direction,
        history: History,
    },
    HistoryUnavailable {
        room: String,
    },
    Members {
        room: String,
        members: Result<Vec<ChatMember>, &'static str>,
    },
    SendResult {
        room: String,
        body: String,
        result: Result<(), &'static str>,
    },
    EditResult {
        room: String,
        item: String,
        result: Result<(), String>,
    },
    Reactors {
        room: String,
        item: String,
        key: String,
        after: Option<String>,
        limit: u32,
        result: Result<Vec<Reactor>, String>,
    },
    PollPosted {
        room: String,
        result: Result<(), String>,
    },
    Forwarded {
        room: String,
        result: Result<(), ForwardFailure>,
    },
    Draft {
        room: String,
        body: String,
    },
    Saved {
        room: String,
        name: String,
        result: Result<(), &'static str>,
    },
    Copied(Result<Vec<u8>, &'static str>),
    Sync(bool),
    Error(String),
    LoggedOut,
}

pub fn sort_members(members: &mut [ChatMember]) {
    members.sort_by(|a, b| {
        a.role
            .cmp(&b.role)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
}

pub fn decode_preview(data: &[u8]) -> Option<Picture> {
    decode_picture(data, PREVIEW_WIDTH, PREVIEW_HEIGHT)
}

pub fn decode_view(data: &[u8]) -> Option<Picture> {
    decode_picture(data, VIEW_WIDTH, VIEW_HEIGHT)
}

pub fn decode_picture(data: &[u8], width: u32, height: u32) -> Option<Picture> {
    decode_kept_picture(data, width, height, None)
}

pub fn decode_picture_at(file: &std::path::Path, width: u32, height: u32) -> Option<Picture> {
    let opened = std::fs::File::open(file).ok()?;
    let data = unsafe { memmap2::Mmap::map(&opened) }.ok()?;
    decode_kept_picture(&data, width, height, Some(file))
}

fn decode_kept_picture(
    data: &[u8],
    width: u32,
    height: u32,
    kept: Option<&std::path::Path>,
) -> Option<Picture> {
    #[cfg(feature = "discord")]
    if let Some(video) = VIDEO_PICTURES.get()
        && let Some(picture) = video(data, width, height, kept)
    {
        return picture;
    }
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    if let Some(format) = reader.format()
        && let Some(animation) = decode_animation(data, format, width, height, kept)
    {
        return Some(animation);
    }
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().ok()?;
    let picture = if decoded.width() > width || decoded.height() > height {
        decoded.thumbnail(width, height)
    } else {
        decoded
    }
    .into_rgba8();
    Some(Picture {
        width: picture.width(),
        height: picture.height(),
        rgba: Pixels::new(picture.width(), picture.height(), picture.into_raw()),
        animation: None,
    })
}

pub fn decode_svg(data: &[u8], width: u32, height: u32) -> Option<Picture> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(data, &usvg::Options::default()).ok()?;
    let size = tree.size();
    let scale = (width as f32 / size.width()).min(height as f32 / size.height());
    let (w, h) = (
        ((size.width() * scale).round() as u32).max(1),
        ((size.height() * scale).round() as u32).max(1),
    );
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let pixel = pixel.demultiply();
            [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]
        })
        .collect();
    Some(Picture {
        width: w,
        height: h,
        rgba: Pixels::new(w, h, rgba),
        animation: None,
    })
}

fn decode_animation(
    data: &[u8],
    format: image::ImageFormat,
    width: u32,
    height: u32,
    kept: Option<&std::path::Path>,
) -> Option<Picture> {
    use image::ImageFormat;
    let format = match format {
        ImageFormat::Gif => AnimationFormat::Gif,
        ImageFormat::Png => AnimationFormat::Png,
        ImageFormat::WebP => AnimationFormat::WebP,
        _ => return None,
    };
    let delays = frame_delays(data, format)?;
    (delays.len() > 1).then_some(())?;
    let ((full_width, full_height), mut frames) = image_frames(std::io::Cursor::new(data), format)?;
    let (width, height) = fit(full_width, full_height, width, height);
    let first = shrink(frames.next()?.ok()?.into_buffer(), width, height);
    Some(Picture {
        width,
        height,
        rgba: Pixels::new(width, height, first),
        animation: Some(Animation {
            delays,
            plays: if format == AnimationFormat::Png {
                apng_plays(data)
            } else {
                0
            },
            file: AnimationFile::of(data, kept),
            format,
        }),
    })
}

pub fn frame_delays(data: &[u8], format: AnimationFormat) -> Option<Vec<u32>> {
    let delays = match format {
        AnimationFormat::Gif => gif_delays(data),
        AnimationFormat::Png => apng_delays(data)?,
        AnimationFormat::WebP => webp_delays(data)?,
        #[cfg(feature = "discord")]
        AnimationFormat::Video | AnimationFormat::Lottie => return None,
    };
    Some(
        delays
            .into_iter()
            .map(|delay| if delay < 20 { 100 } else { delay })
            .collect(),
    )
}

fn gif_delays(data: &[u8]) -> Vec<u32> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::Indexed);
    options.skip_frame_decoding(true);
    let Ok(mut decoder) = options.read_info(data) else {
        return vec![];
    };
    let mut delays = Vec::new();
    while let Ok(Some(frame)) = decoder.read_next_frame() {
        delays.push(u32::from(frame.delay) * 10);
    }
    delays
}

fn apng_delays(data: &[u8]) -> Option<Vec<u32>> {
    (data.get(..8)? == b"\x89PNG\r\n\x1a\n").then_some(())?;
    let number = |bytes: &[u8]| u16::from_be_bytes([bytes[0], bytes[1]]);
    let mut count = None;
    let mut delays = Vec::new();
    let mut at = 8usize;
    while let Some(header) = data.get(at..at + 8) {
        let size = u32::from_be_bytes(header[..4].try_into().ok()?) as usize;
        let body = data.get(at + 8..(at + 8).checked_add(size)?)?;
        match &header[4..] {
            b"acTL" => count = Some(u32::from_be_bytes(body.get(..4)?.try_into().ok()?)),
            b"fcTL" => {
                let numerator = u32::from(number(body.get(20..22)?));
                let denominator = match number(body.get(22..24)?) {
                    0 => 100,
                    denominator => u32::from(denominator),
                };
                delays.push(numerator * 1000 / denominator);
            }
            b"IEND" => break,
            _ => {}
        }
        at += 12 + size;
    }
    delays.truncate(usize::try_from(count?).ok()?);
    Some(delays)
}

fn apng_plays(data: &[u8]) -> u32 {
    let mut at = 8usize;
    while let Some(header) = data.get(at..at + 8) {
        let Ok(size) = <[u8; 4]>::try_from(&header[..4]).map(u32::from_be_bytes) else {
            return 0;
        };
        if &header[4..] == b"acTL" {
            return data
                .get(at + 12..at + 16)
                .and_then(|plays| <[u8; 4]>::try_from(plays).ok())
                .map_or(0, u32::from_be_bytes);
        }
        if &header[4..] == b"IDAT" {
            return 0;
        }
        at += 12 + size as usize;
    }
    0
}

#[cfg(test)]
mod name_style_tests {
    use super::NameStyle;

    #[test]
    fn a_role_color_replaces_the_colors_and_keeps_font_and_effect() {
        let style = NameStyle::new(3, 8, &[0x111111, 0x222222]);
        let under = style.under_role(Some(0xabcdef));
        assert_eq!((under.font, under.effect), (3, 8));
        assert_eq!(under.colors(), [0xabcdef]);
    }

    #[test]
    fn without_a_role_color_the_style_stays_whole() {
        let style = NameStyle::new(3, 8, &[0x111111, 0x222222]);
        assert_eq!(style.under_role(None), style);
    }
}

#[cfg(test)]
mod apng_plays_tests {
    use super::apng_plays;

    #[test]
    fn an_animated_png_says_how_many_times_it_plays() {
        let chunk = |name: &[u8; 4], body: &[u8]| {
            let mut bytes = (body.len() as u32).to_be_bytes().to_vec();
            bytes.extend_from_slice(name);
            bytes.extend_from_slice(body);
            bytes.extend_from_slice(&[0; 4]);
            bytes
        };
        let png = |plays: u32| {
            let mut data = b"\x89PNG\r\n\x1a\n".to_vec();
            data.extend(chunk(b"IHDR", &[0; 13]));
            let mut control = 2u32.to_be_bytes().to_vec();
            control.extend_from_slice(&plays.to_be_bytes());
            data.extend(chunk(b"acTL", &control));
            data.extend(chunk(b"IDAT", &[0]));
            data
        };
        assert_eq!(apng_plays(&png(1)), 1);
        assert_eq!(apng_plays(&png(0)), 0, "for ever");
        assert_eq!(apng_plays(b"not a picture"), 0);
    }
}

fn webp_delays(data: &[u8]) -> Option<Vec<u32>> {
    (data.get(..4)? == b"RIFF" && data.get(8..12)? == b"WEBP").then_some(())?;
    let mut delays = Vec::new();
    let mut at = 12usize;
    while let Some(header) = data.get(at..at + 8) {
        let size = u32::from_le_bytes(header[4..].try_into().ok()?) as usize;
        if &header[..4] == b"ANMF" {
            let duration = data.get(at + 20..at + 23)?;
            delays.push(u32::from_le_bytes([
                duration[0],
                duration[1],
                duration[2],
                0,
            ]));
        }
        at = at.checked_add(8 + size + size % 2)?;
    }
    Some(delays)
}

pub fn image_frames<'a>(
    cursor: impl std::io::BufRead + std::io::Seek + 'a,
    format: AnimationFormat,
) -> Option<((u32, u32), image::Frames<'a>)> {
    use image::{AnimationDecoder, ImageDecoder, codecs};
    const MAX_SIDE: u32 = 8192;
    const MAX_PIXELS: u64 = 4096 * 4096;
    let fits = |(w, h): (u32, u32)| {
        (w <= MAX_SIDE && h <= MAX_SIDE && u64::from(w) * u64::from(h) <= MAX_PIXELS)
            .then_some((w, h))
    };
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(256 * 1024 * 1024);
    match format {
        AnimationFormat::Gif => {
            let mut decoder = codecs::gif::GifDecoder::new(cursor).ok()?;
            let size = fits(decoder.dimensions())?;
            decoder.set_limits(limits).ok()?;
            Some((size, decoder.into_frames()))
        }
        AnimationFormat::Png => {
            let decoder = codecs::png::PngDecoder::with_limits(cursor, limits).ok()?;
            decoder.is_apng().ok()?.then_some(())?;
            let size = fits(decoder.dimensions())?;
            Some((size, decoder.apng().ok()?.into_frames()))
        }
        AnimationFormat::WebP => {
            let mut decoder = codecs::webp::WebPDecoder::new(cursor).ok()?;
            decoder.has_animation().then_some(())?;
            let size = fits(decoder.dimensions())?;
            decoder.set_limits(limits).ok()?;
            Some((size, decoder.into_frames()))
        }
        #[cfg(feature = "discord")]
        AnimationFormat::Video | AnimationFormat::Lottie => None,
    }
}

fn shrink(frame: image::RgbaImage, width: u32, height: u32) -> Vec<u8> {
    if frame.dimensions() == (width, height) {
        frame.into_raw()
    } else {
        image::imageops::thumbnail(&frame, width, height).into_raw()
    }
}

pub fn fit(width: u32, height: u32, max_width: u32, max_height: u32) -> (u32, u32) {
    let scale = f64::min(
        1.0,
        f64::min(
            f64::from(max_width) / f64::from(width),
            f64::from(max_height) / f64::from(height),
        ),
    );
    let side = |side: u32| ((f64::from(side) * scale).round() as u32).max(1);
    (side(width), side(height))
}

#[cfg(feature = "discord")]
impl Animation {
    pub fn lottie(data: &[u8], kept: Option<&std::path::Path>, delays: Vec<u32>) -> Self {
        Self {
            delays,
            plays: 0,
            file: AnimationFile::of(data, kept),
            format: AnimationFormat::Lottie,
        }
    }

    pub fn video(data: &[u8], kept: Option<&std::path::Path>, delays: Vec<u32>) -> Self {
        Self {
            delays,
            plays: 0,
            file: AnimationFile::of(data, kept),
            format: AnimationFormat::Video,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    pub room: String,
    pub author: String,
    pub body: String,
    pub avatar: Option<String>,
    pub mention: bool,
}

#[derive(Clone, Debug)]
pub struct Alert {
    pub room: String,
    pub title: String,
    pub body: String,
    pub picture: Option<Arc<Picture>>,
    pub call: bool,
    pub mention: bool,
}

pub fn plain_snippet(markdown: &str) -> String {
    use pulldown_cmark::{Event, Parser, TagEnd};
    let mut text = String::new();
    for event in Parser::new(markdown) {
        match event {
            Event::Text(part) | Event::Code(part) => text.push_str(&part),
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph)
                if !text.is_empty() =>
            {
                break;
            }
            _ => {}
        }
    }
    text
}

pub fn notification_text(markdown: &str) -> String {
    use pulldown_cmark::{Event, Parser, TagEnd};
    const LIMIT: usize = 300;
    let mut text = String::new();
    for event in Parser::new(markdown) {
        match event {
            Event::Text(part) | Event::Code(part) => text.push_str(&part),
            Event::SoftBreak
            | Event::HardBreak
            | Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::Heading(_))
                if !text.is_empty() && !text.ends_with('\n') =>
            {
                text.push('\n');
            }
            _ => {}
        }
    }
    let text = text.trim_end();
    match text.char_indices().nth(LIMIT) {
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
        None => text.to_owned(),
    }
}
