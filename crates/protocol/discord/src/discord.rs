#[cfg(feature = "discord")]
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
pub use selixyyap_model::discord_ids::{DM_GUILD, PREFIX, item_order, room_id, sender_id, server_id};

#[cfg(feature = "discord")]
use futures_util::future::{AbortHandle, AbortRegistration, Abortable};
#[cfg(feature = "discord")]
use tokio::{
    sync::{Notify, mpsc::UnboundedSender},
    task::JoinSet,
};
#[cfg(feature = "discord")]
use selixyyap_discord::{
    marked::{ChannelMarks, MarkedChannel, MarkedServer},
    ready::{Access, PRIVATE},
    service::{Conversation, Discord, Snapshot, VoiceMember},
};

#[cfg(feature = "discord")]
use selixyyap_model::chat::{self, ChatRoom, ChatServer, Event, Reacts, VoicePerson};
use selixyyap_model::network::Network;

pub const KEPT_CHANNELS: usize = 40;
pub const KEPT_MESSAGES: usize = 200;

pub fn set_custom_games(games: &[(String, String)]) {
    #[cfg(feature = "discord")]
    selixyyap_discord::game_detection::custom_games::set(
        games
            .iter()
            .map(
                |(executable, name)| selixyyap_discord::game_detection::custom_games::CustomGame {
                    executable: executable.clone(),
                    name: name.clone(),
                },
            )
            .collect(),
    );
    #[cfg(not(feature = "discord"))]
    let _ = games;
}

#[cfg(feature = "discord")]
use selixyyap_model::chat::is_frame_layer;

pub const REQUESTS: &str = "Message requests";
pub const SPAM: &str = "Spam";
#[cfg(feature = "discord")]
const MAX_PICTURE_BYTES: usize = 4 * 1024 * 1024;
#[cfg(feature = "discord")]
const BANNER_SIZE: (u32, u32) = (600, 240);
#[cfg(feature = "discord")]
const PICTURE_SIZE: u32 = 128;
#[cfg(feature = "discord")]
const COLLECTIBLE_SIZE: (u32, u32) = (448, 160);
#[cfg(feature = "discord")]
const FRAME_SIZE: (u32, u32) = (460, 1600);
#[cfg(feature = "discord")]
const BADGE_SIZE: u32 = 40;
#[cfg(feature = "discord")]
const EFFECT_SIZE: (u32, u32) = (340, 680);
#[cfg(feature = "discord")]
const PARALLEL_DOWNLOADS: usize = 16;
#[cfg(feature = "discord")]
const PARALLEL_DECODES: usize = 4;
#[cfg(feature = "discord")]
const PARALLEL_BUFFERS: usize = PARALLEL_DOWNLOADS + PARALLEL_DECODES;
#[cfg(feature = "discord")]
const PREFETCH_WORKERS: usize = PARALLEL_DOWNLOADS;
#[cfg(feature = "discord")]
const PICTURE_TRIES: u32 = 6;
#[cfg(feature = "discord")]
const FIRST_WAIT: Duration = Duration::from_secs(10);
#[cfg(feature = "discord")]
const LAST_WAIT: Duration = Duration::from_secs(5 * 60);

#[cfg(feature = "discord")]
pub fn read_kept(url: &str, mut picture: chat::Picture) -> chat::Picture {
    if picture.animation.is_some()
        && let Some(file) = selixyyap_discord::cache::kept_picture(url)
    {
        picture.read_from(file);
    }
    picture
}

#[cfg(feature = "discord")]
const FOLDER_PREFIX: &str = "discord-folder:";

pub fn sender_user(sender: &str) -> Option<&str> {
    sender.strip_prefix(PREFIX)
}

pub fn parse_room(id: &str) -> Option<(&str, &str)> {
    id.strip_prefix(PREFIX)?.split_once(':')
}

#[cfg(feature = "discord")]
pub use selixyyap_discord::link::Route as DiscordRoute;

#[cfg(feature = "discord")]
pub fn discord_route(link: &str) -> Option<DiscordRoute> {
    selixyyap_discord::link::parse(link)
}

#[cfg(feature = "discord")]
pub fn discord_link(link: &str) -> Option<String> {
    selixyyap_discord::link::parse_written(link).map(|(_, link)| link)
}

pub fn parse_server(id: &str) -> Option<&str> {
    id.strip_prefix(PREFIX).filter(|guild| !guild.contains(':'))
}

#[cfg(feature = "discord")]
pub fn parse_folder(id: &str) -> Option<&str> {
    id.strip_prefix(FOLDER_PREFIX)
}

#[cfg(feature = "discord")]
pub fn server_list_folders(
    entries: &[chat::ServerListEntry],
) -> Vec<selixyyap_discord::settings::Folder> {
    entries
        .iter()
        .filter_map(|entry| {
            let servers: Vec<String> = entry
                .servers
                .iter()
                .filter_map(|id| parse_server(id).map(str::to_owned))
                .collect();
            let folder = entry.folder.as_ref();
            (!servers.is_empty()).then(|| selixyyap_discord::settings::Folder {
                id: folder
                    .and_then(|folder| parse_folder(&folder.id))
                    .unwrap_or_default()
                    .to_owned(),
                name: folder.and_then(|folder| folder.name.clone()),
                color: folder.and_then(|folder| folder.color),
                servers,
            })
        })
        .collect()
}

pub fn status_parts(status: &str) -> (Option<String>, &str) {
    #[cfg(feature = "discord")]
    if let Some((emoji, words)) = selixyyap_discord::member_list::status_emoji(status) {
        return (emoji_picture(&emoji.id), words);
    }
    (None, status)
}

pub fn emoji_picture(id: &str) -> Option<String> {
    #[cfg(feature = "discord")]
    return Some(selixyyap_model::chat::emoji_picture_by_id(id));
    #[cfg(not(feature = "discord"))]
    {
        let _ = id;
        None
    }
}

#[cfg(feature = "discord")]
fn voice_started(snapshot: &Snapshot, channel: &str) -> Option<u64> {
    snapshot
        .voice
        .get(channel)
        .is_some_and(|members| !members.is_empty())
        .then(|| snapshot.voice_started.get(channel).copied())
        .flatten()
}

#[cfg(feature = "discord")]
fn in_voice(snapshot: &Snapshot, channel: &str) -> Vec<VoicePerson> {
    snapshot
        .voice
        .get(channel)
        .into_iter()
        .flatten()
        .map(voice_person)
        .collect()
}

#[cfg(feature = "discord")]
pub fn server_tag(tag: Option<selixyyap_discord::message::Tag>) -> Option<chat::ServerTag> {
    let tag = tag?;
    Some(chat::ServerTag {
        text: tag.text,
        badge: tag.badge,
        guild: tag.guild,
    })
}

#[cfg(feature = "discord")]
pub fn presence(presence: selixyyap_discord::member_list::Presence) -> chat::Presence {
    use selixyyap_discord::member_list::Presence as Discord;
    match presence {
        Discord::Online => chat::Presence::Online,
        Discord::Mobile => chat::Presence::Mobile,
        Discord::Idle => chat::Presence::Idle,
        Discord::DoNotDisturb => chat::Presence::DoNotDisturb,
        Discord::Offline => chat::Presence::Offline,
    }
}

#[cfg(feature = "discord")]
fn voice_person(member: &selixyyap_discord::service::VoiceMember) -> VoicePerson {
    VoicePerson {
        id: member.user_id.clone(),
        name: member.name.clone(),
        avatar: Some(member.avatar.clone()),
        muted: member.muted,
        deafened: member.deafened,
        server_muted: member.server_muted,
        server_deafened: member.server_deafened,
        streaming: member.streaming,
        video: member.video,
        elsewhere: member.elsewhere,
    }
}

#[cfg(feature = "discord")]
pub fn index(snapshot: &Snapshot, show_hidden: bool) -> (Vec<Arc<ChatRoom>>, Vec<Arc<ChatServer>>) {
    let mut index = Index::default();
    index.update(snapshot, show_hidden);
    (
        index.rooms().cloned().collect(),
        index.servers().cloned().collect(),
    )
}

#[cfg(feature = "discord")]
#[derive(Default)]
pub struct Index {
    dms: Vec<Arc<ChatRoom>>,
    dm_sources: HashMap<String, IndexedDm>,
    me: String,
    servers: Vec<Indexed>,
}

#[cfg(feature = "discord")]
struct IndexedDm {
    source: Arc<Conversation>,
    premium: u8,
    voice: Vec<VoiceMember>,
    room: Arc<ChatRoom>,
}

#[cfg(feature = "discord")]
struct Indexed {
    source: MarkedServer,
    show_hidden: bool,
    premium: u8,
    voice: Vec<(
        String,
        Vec<selixyyap_discord::service::VoiceMember>,
        Option<u64>,
    )>,
    listed: Option<(String, u64)>,
    viewing: Vec<String>,
    rooms: Vec<Arc<ChatRoom>>,
    server: Arc<ChatServer>,
}

#[cfg(feature = "discord")]
impl Indexed {
    fn voice<'a>(
        snapshot: &'a Snapshot,
        server: &'a selixyyap_discord::ready::Server,
    ) -> impl Iterator<
        Item = (
            &'a String,
            &'a Vec<selixyyap_discord::service::VoiceMember>,
            Option<u64>,
        ),
    > {
        server.voice_channels.iter().filter_map(|channel| {
            snapshot
                .voice
                .get_key_value(&channel.id)
                .filter(|(_, members)| !members.is_empty())
                .map(|(id, members)| (id, members, voice_started(snapshot, id)))
        })
    }

    fn listed<'a>(
        snapshot: &'a Snapshot,
        server: &selixyyap_discord::ready::Server,
    ) -> Option<&'a (String, u64)> {
        snapshot
            .listed
            .as_ref()
            .filter(|(channel, _)| server.text_channels.iter().any(|text| &text.id == channel))
    }

    fn viewing(snapshot: &Snapshot, server: &selixyyap_discord::ready::Server) -> Vec<String> {
        snapshot
            .viewing
            .iter()
            .filter(|viewing| server.threads.iter().any(|thread| &thread.id == *viewing))
            .cloned()
            .collect()
    }

    fn current(
        &self,
        snapshot: &Snapshot,
        server: &MarkedServer,
        show_hidden: bool,
        premium: u8,
    ) -> bool {
        Arc::ptr_eq(&self.source.server, &server.server)
            && Arc::ptr_eq(&self.source.marks, &server.marks)
            && self.show_hidden == show_hidden
            && self.premium == premium
            && self.listed.as_ref() == Self::listed(snapshot, server)
            && self.viewing == Self::viewing(snapshot, server)
            && Self::voice(snapshot, server)
                .map(Some)
                .chain(std::iter::once(None))
                .zip(self.voice.iter().map(Some).chain(std::iter::once(None)))
                .all(|(now, then)| match (now, then) {
                    (Some((id, members, started)), Some((was_id, was, was_started))) => {
                        id == was_id && members == was && started == *was_started
                    }
                    (None, None) => true,
                    _ => false,
                })
    }
}

#[cfg(feature = "discord")]
impl Index {
    pub fn rooms(&self) -> impl Iterator<Item = &Arc<ChatRoom>> {
        self.dms
            .iter()
            .chain(self.servers.iter().flat_map(|indexed| &indexed.rooms))
    }

    pub fn servers(&self) -> impl Iterator<Item = &Arc<ChatServer>> {
        self.servers.iter().map(|indexed| &indexed.server)
    }

    pub fn update(&mut self, snapshot: &Snapshot, show_hidden: bool) {
        let premium = snapshot
            .account
            .as_ref()
            .map_or(0, |account| account.premium_type);
        let me = snapshot.user_id.as_deref().unwrap_or_default();
        let mut kept: std::collections::HashMap<String, Indexed> =
            std::mem::take(&mut self.servers)
                .into_iter()
                .map(|indexed| (indexed.source.id.clone(), indexed))
                .collect();
        let folders: std::collections::HashMap<&str, &selixyyap_discord::settings::Folder> = snapshot
            .folders
            .iter()
            .flat_map(|folder| folder.servers.iter().map(move |id| (id.as_str(), folder)))
            .collect();
        for server in &snapshot.servers {
            let folder = folders
                .get(server.id.as_str())
                .map(|folder| chat::ServerFolder {
                    id: format!("{FOLDER_PREFIX}{}", folder.id),
                    name: folder.name.clone(),
                    color: folder.color,
                });
            let mut indexed = match kept.remove(&server.id) {
                Some(indexed) if indexed.current(snapshot, server, show_hidden, premium) => indexed,
                last => {
                    let (made, mut listed) = server_rooms(snapshot, server, show_hidden, premium);
                    listed.folder.clone_from(&folder);
                    let (mut rooms, shown) = match last {
                        Some(last) if *last.server == listed => (last.rooms, last.server),
                        Some(last) => (last.rooms, Arc::new(listed)),
                        None => (vec![], Arc::new(listed)),
                    };
                    chat::share_list(&mut rooms, made);
                    Indexed {
                        source: server.clone(),
                        show_hidden,
                        premium,
                        voice: Indexed::voice(snapshot, server)
                            .map(|(id, members, started)| (id.clone(), members.clone(), started))
                            .collect(),
                        listed: Indexed::listed(snapshot, server).cloned(),
                        viewing: Indexed::viewing(snapshot, server),
                        rooms,
                        server: shown,
                    }
                }
            };
            if indexed.server.folder != folder {
                Arc::make_mut(&mut indexed.server).folder = folder;
            }
            self.servers.push(indexed);
        }
        self.update_dms(snapshot, premium, me);
    }

    fn update_dms(&mut self, snapshot: &Snapshot, premium: u8, me: &str) {
        if self.me != me {
            self.dm_sources.clear();
            me.clone_into(&mut self.me);
        }
        self.dms.clear();
        for dm in &snapshot.conversations {
            let voice = snapshot.voice.get(&dm.id).map_or(&[][..], Vec::as_slice);
            let current = |indexed: &IndexedDm| {
                Arc::ptr_eq(&indexed.source, dm)
                    && indexed.premium == premium
                    && indexed.voice == voice
            };
            let room = match self.dm_sources.get_mut(dm.id.as_str()) {
                Some(indexed) if current(indexed) => indexed.room.clone(),
                Some(indexed) => {
                    let room = dm_room(snapshot, dm, premium, me);
                    if *indexed.room != room {
                        indexed.room = Arc::new(room);
                    }
                    indexed.source = dm.clone();
                    indexed.premium = premium;
                    voice.clone_into(&mut indexed.voice);
                    indexed.room.clone()
                }
                None => {
                    let room = Arc::new(dm_room(snapshot, dm, premium, me));
                    let indexed = IndexedDm {
                        source: dm.clone(),
                        premium,
                        voice: voice.to_vec(),
                        room: room.clone(),
                    };
                    self.dm_sources.insert(dm.id.clone(), indexed);
                    room
                }
            };
            self.dms.push(room);
        }
        if self.dm_sources.len() > self.dms.len() {
            let open: HashSet<&str> = snapshot
                .conversations
                .iter()
                .map(|dm| dm.id.as_str())
                .collect();
            self.dm_sources.retain(|id, _| open.contains(id.as_str()));
        }
    }

    #[cfg(test)]
    fn update_into(
        &mut self,
        snapshot: &Snapshot,
        show_hidden: bool,
        rooms: &mut Vec<Arc<ChatRoom>>,
        servers: &mut Vec<Arc<ChatServer>>,
    ) -> bool {
        self.update(snapshot, show_hidden);
        chat::sync_list(rooms, self.rooms()) | chat::sync_list(servers, self.servers())
    }
}

#[cfg(feature = "discord")]
const DISCORD_EPOCH: u64 = 1_420_070_400_000;

#[cfg(feature = "discord")]
pub fn listed_thread(
    server: &selixyyap_discord::ready::Server,
    names: &selixyyap_discord::message::Names,
    thread: &selixyyap_discord::ready::Channel,
    marks: ChannelMarks,
) -> Option<chat::ListedThread> {
    let details = thread.thread.as_deref()?;
    let last = details
        .last_message
        .max(thread.id.parse().unwrap_or_default());
    let person = |user: &str| {
        Some(chat::ThreadPerson {
            name: names.name(&server.id, user)?.to_owned(),
            avatar: names.avatar(Some(&server.id), user),
            color: server.color(names.roles(&server.id, user)),
        })
    };
    let recent = details.recent.as_deref().map(|recent| chat::RecentMessage {
        author: thread_person(server, names, &recent.author),
        text: one_line(&chat::notification_text(
            &names.render(Some(server), &recent.content),
        )),
    });
    Some(chat::ListedThread {
        room: room_id(&server.id, &thread.id),
        name: thread.name.clone(),
        private: details.private,
        joined: details.joined,
        archived: details.archived,
        last,
        active_ms: (last >> 22) + DISCORD_EPOCH,
        owner: details.owner.as_deref().and_then(person),
        recent,
        members: details.members,
        member_avatars: details
            .member_preview
            .iter()
            .map(|user| names.avatar(Some(&server.id), user))
            .collect(),
        tags: details.tags.clone(),
        pinned: details.pinned,
        replies: details.messages,
        opened: marks.opened,
        unread: marks.opened && marks.unread,
        created_ms: (thread.id.parse::<u64>().unwrap_or_default() >> 22) + DISCORD_EPOCH,
    })
}

#[cfg(feature = "discord")]
fn thread_person(
    server: &selixyyap_discord::ready::Server,
    names: &selixyyap_discord::message::Names,
    user: &str,
) -> chat::ThreadPerson {
    chat::ThreadPerson {
        name: names.name(&server.id, user).unwrap_or("Unknown").to_owned(),
        avatar: names.avatar(Some(&server.id), user),
        color: server.color(names.roles(&server.id, user)),
    }
}

#[cfg(feature = "discord")]
pub fn post_starter(
    server: &selixyyap_discord::ready::Server,
    names: &selixyyap_discord::message::Names,
    starter: &selixyyap_discord::forum::Starter,
) -> chat::PostStarter {
    chat::PostStarter {
        author: thread_person(server, names, &starter.author),
        text: one_line(&chat::notification_text(
            &names.render(Some(server), &starter.content),
        )),
        reaction: starter
            .reaction
            .as_ref()
            .map(|(emoji, count)| (shown_emoji(emoji), *count)),
        picture: starter.picture.clone(),
        spoiler: starter.spoiler,
    }
}

#[cfg(feature = "discord")]
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(feature = "discord")]
pub fn shown_emoji(emoji: &selixyyap_discord::forum::Emoji) -> chat::ShownEmoji {
    use selixyyap_discord::forum::Emoji;
    match emoji {
        Emoji::Unicode(text) => chat::ShownEmoji {
            text: text.clone(),
            picture: None,
        },
        Emoji::Custom { id, name } => chat::ShownEmoji {
            text: format!(":{name}:"),
            picture: Some(selixyyap_discord::ready::custom_emoji(id, false, 48)),
        },
    }
}

#[cfg(feature = "discord")]
pub fn forum_tags(forum: &selixyyap_discord::forum::Forum) -> Vec<chat::ForumTag> {
    forum
        .tags
        .iter()
        .map(|tag| chat::ForumTag {
            id: tag.id.clone(),
            name: tag.name.clone(),
            emoji: tag.emoji.as_ref().map(shown_emoji),
            moderated: tag.moderated,
        })
        .collect()
}

#[cfg(feature = "discord")]
fn read_item(last_read: u64) -> Option<String> {
    (last_read != 0).then(|| format!("d:{last_read}"))
}

#[cfg(feature = "discord")]
fn dm_room(snapshot: &Snapshot, dm: &Conversation, premium: u8, me: &str) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        id: room_id(PRIVATE, &dm.id),
        network: Network::Discord,
        capabilities: Network::Discord.capabilities(),
        last_activity: Some(dm.last_activity).filter(|at| *at > 0),
        name: dm.name.clone(),
        direct: true,
        voice: false,
        encrypted: false,
        members: dm.people as u64,
        unread: u64::from(dm.unread),
        mentions: dm.mentions,
        muted: dm.muted,
        last_read: read_item(dm.last_read),
        locked: false,
        join_locked: false,
        read_only: dm.request,
        reacts: if dm.request {
            Reacts::None
        } else {
            Reacts::Any
        },
        slowed: false,
        timed_out_until: None,
        category: match (dm.request, dm.spam) {
            (_, true) => SPAM,
            (true, false) => REQUESTS,
            _ => "",
        }
        .into(),
        category_id: None,
        request: dm.request,
        person: dm.person.clone(),
        people: in_voice(snapshot, &dm.id),
        ringing: dm
            .ringing
            .iter()
            .filter(|person| person.user_id != me)
            .map(voice_person)
            .collect(),
        incoming: dm.ringing.iter().any(|person| person.user_id == me),
        avatar: dm.avatar.clone(),
        decoration: dm.decoration.clone(),
        nameplate: dm.nameplate.clone().map(|plate| Arc::new(plate.into())),
        style: dm.style.map(|style| Arc::new(style.into())),
        upload_limit: selixyyap_discord::api::upload_limit(premium, None),
        presence: dm.presence.map(presence),
        activity: dm.activity.clone(),
        activities: dm.activities.clone(),
        parent: None,
        forum: false,
        mark: Default::default(),
        unlisted: false,
        tag: server_tag(dm.tag.clone()),
        official: dm.official,
        empty: dm.empty,
        preview: dm.preview.as_ref().map(|preview| {
            Box::new(chat::RequestPreview {
                text: match (preview.text.trim(), preview.files) {
                    ("", 0) => String::new(),
                    ("", 1) => "Sent a file".into(),
                    ("", files) => format!("Sent {files} files"),
                    (text, _) => one_line(&chat::notification_text(text)),
                },
                at: selixyyap_discord::message::snowflake_ms(&preview.id),
            })
        }),
        voice_started: None,
        group: Default::default(),
    }
}

#[cfg(feature = "discord")]
fn server_rooms(
    snapshot: &Snapshot,
    server: &MarkedServer,
    show_hidden: bool,
    premium: u8,
) -> (Vec<ChatRoom>, ChatServer) {
    let me = snapshot.user_id.as_deref().unwrap_or_default();
    let names = snapshot.names.read();
    let text = server.text_channels().map(|channel| (false, channel));
    let voice = server.voice_channels().map(|channel| (true, channel));
    let mut listed: Vec<_> = text
        .chain(voice)
        .filter(|(_, channel)| show_hidden || channel.marks.access != Access::Hidden)
        .collect();
    let mut rooms = Vec::with_capacity(listed.len());
    listed.sort_by_cached_key(|(voice, channel)| {
        (
            server.category_order(channel),
            *voice,
            channel.position,
            channel.id.clone(),
        )
    });
    let mut threads: std::collections::HashMap<&str, Vec<MarkedChannel<'_>>> =
        std::collections::HashMap::new();
    for thread in server.threads() {
        let Some(details) = thread.thread.as_deref() else {
            continue;
        };
        let marks = thread.marks;
        let relevant = !marks.quiet || marks.unread && !marks.muted || marks.mentions > 0;
        let shown = details.joined && !details.archived && relevant
            || snapshot.viewing.contains(&thread.id);
        if shown
            && marks.access != Access::Hidden
            && let Some(parent) = thread.channel.parent.as_deref()
        {
            threads.entry(parent).or_default().push(thread);
        }
    }
    let mut pinned: Vec<_> = listed
        .iter()
        .filter(|(_, channel)| server.marks.notifications.of(&channel.id).pinned())
        .map(|&(voice, channel)| (voice, channel.position, &channel.channel.id))
        .collect();
    pinned.sort_unstable();
    let pinned = pinned
        .into_iter()
        .map(|(_, _, channel)| room_id(&server.id, channel))
        .collect();
    let follows_only = server.follows_only();
    let unlisted = |channel: &selixyyap_discord::ready::Channel| {
        follows_only
            && !server.marks.notifications.of(&channel.id).pinned()
            && !server
                .marks
                .notifications
                .follows(&channel.id, channel.parent.as_deref())
    };
    let mut channels = Vec::new();
    let mut shared: Option<(&str, Arc<str>)> = None;
    for (voice, MarkedChannel { channel, marks }) in listed {
        let id = room_id(&server.id, &channel.id);
        let category = server.category(channel);
        let category_id = category
            .and(channel.parent.as_deref())
            .map(|parent| match &shared {
                Some((known, id)) if *known == parent => id.clone(),
                _ => shared
                    .insert((parent, room_id(&server.id, parent).into()))
                    .1
                    .clone(),
            });
        let category = category
            .map(|category| category.name.clone())
            .unwrap_or_default();
        rooms.push(if voice {
            ChatRoom {
                thread_owner: None,
                id: id.clone(),
                network: Network::Discord,
                capabilities: Network::Discord.capabilities(),
                name: channel.name.clone(),
                direct: false,
                voice: true,
                encrypted: false,
                members: snapshot
                    .voice
                    .get(&channel.id)
                    .map_or(0, |members| members.len() as u64),
                unread: u64::from(marks.unread),
                mentions: marks.mentions,
                muted: marks.muted,
                last_read: read_item(marks.last_read),
                locked: marks.access == Access::Hidden,
                join_locked: marks.access != Access::Join,
                read_only: !server.may_send(channel, me, &server.marks.roles),
                reacts: reacts(server, channel, me),
                slowed: server.slowed(channel, me, &server.marks.roles),
                timed_out_until: server.my_timeout.as_ref().map(|timeout| timeout.until),
                category,
                category_id: category_id.clone(),
                request: false,
                person: None,
                people: in_voice(snapshot, &channel.id),
                voice_started: voice_started(snapshot, &channel.id),
                group: Default::default(),
                last_activity: None,
                ringing: vec![],
                incoming: false,
                avatar: None,
                decoration: None,
                nameplate: None,
                style: None,
                presence: None,
                activity: None,
                activities: Default::default(),
                upload_limit: selixyyap_discord::api::upload_limit(
                    premium,
                    Some(server.premium_tier),
                ),
                parent: None,
                forum: false,
                mark: mark(server, channel),
                unlisted: false,
                tag: None,
                official: false,
                empty: false,
                preview: None,
            }
        } else {
            ChatRoom {
                thread_owner: None,
                id: id.clone(),
                network: Network::Discord,
                capabilities: Network::Discord.capabilities(),
                name: channel.name.clone(),
                direct: false,
                voice: false,
                encrypted: false,
                members: snapshot
                    .listed
                    .as_ref()
                    .filter(|(listed, _)| *listed == channel.id)
                    .map_or(0, |(_, count)| *count),
                unread: u64::from(marks.unread),
                mentions: marks.mentions,
                muted: marks.muted,
                last_read: read_item(marks.last_read),
                locked: marks.access == Access::Hidden,
                join_locked: false,
                read_only: marks.access == Access::Locked,
                reacts: reacts(server, channel, me),
                slowed: server.slowed(channel, me, &server.marks.roles),
                timed_out_until: server.my_timeout.as_ref().map(|timeout| timeout.until),
                category,
                category_id: category_id.clone(),
                request: false,
                person: None,
                people: vec![],
                ringing: vec![],
                incoming: false,
                avatar: None,
                decoration: None,
                nameplate: None,
                style: None,
                presence: None,
                activity: None,
                activities: Default::default(),
                upload_limit: selixyyap_discord::api::upload_limit(
                    premium,
                    Some(server.premium_tier),
                ),
                parent: None,
                forum: channel.forum.is_some(),
                mark: mark(server, channel),
                unlisted: unlisted(channel),
                tag: None,
                official: false,
                empty: false,
                preview: None,
                voice_started: None,
            group: Default::default(),
                last_activity: None,
            }
        });
        channels.push(id);
        let parent = rooms.len() - 1;
        for thread in threads.remove(channel.id.as_str()).into_iter().flatten() {
            let room = thread_room(server, thread, &rooms[parent], me, premium, &names);
            channels.push(room.id.clone());
            rooms.push(room);
        }
    }
    let server = ChatServer {
        id: server_id(&server.id),
        name: server.name.clone(),
        channels,
        discord: true,
        muted: server.marks.muted,
        silent: false,
        unavailable: server.unavailable,
        icon: server.icon.clone(),
        tag: server_tag(server.tag.clone()),
        folder: None,
        hide_muted: server.marks.notifications.hide_muted_channels,
        community: server.community,
        onboarding: server.onboarding,
        afk_channel: server
            .afk_channel
            .as_deref()
            .map(|channel| room_id(&server.id, channel)),
        pinned,
        banner: server.banner.clone(),
        verified: server.verified,
        boosts: server.boost_bar.then_some(server.boosts),
        premium_tier: (server.premium_tier > 0).then_some(server.premium_tier),
        events: server
            .events
            .iter()
            .map(|event| chat::ServerEvent {
                id: event.id.clone(),
                name: event.name.clone(),
                start: selixyyap_discord::message::iso_ms(&event.start)
                    .map_or(0, |ms| i64::try_from(ms / 1000).unwrap_or(0)),
                location: event.location.clone(),
                active: event.status == 2,
                interested: event.interested,
            })
            .collect(),
    };
    (rooms, server)
}

#[cfg(feature = "discord")]
fn reacts(server: &MarkedServer, channel: &selixyyap_discord::ready::Channel, me: &str) -> Reacts {
    use selixyyap_discord::ready::permission::{
        ADD_REACTIONS, ALL, SEND_MESSAGES, SEND_MESSAGES_IN_THREADS,
    };
    let permissions = if server.roles.is_empty() {
        ADD_REACTIONS | SEND_MESSAGES | SEND_MESSAGES_IN_THREADS
    } else {
        server.channel_permissions(channel, me, &server.marks.roles)
    };
    let reopens = SEND_MESSAGES | SEND_MESSAGES_IN_THREADS;
    let shut = channel.thread.as_ref().is_some_and(|thread| {
        thread.archived && (thread.locked || permissions & reopens != reopens)
    });
    if server.my_timeout.is_some() && permissions != ALL || shut {
        Reacts::None
    } else if permissions & ADD_REACTIONS != 0 {
        Reacts::Any
    } else {
        Reacts::Existing
    }
}

#[cfg(feature = "discord")]
fn mark(server: &MarkedServer, channel: &selixyyap_discord::ready::Channel) -> chat::ChannelMark {
    use chat::MarkKind;
    chat::ChannelMark {
        kind: if server.rules_channel.as_deref() == Some(channel.id.as_str()) {
            MarkKind::Rules
        } else if channel.announcement {
            MarkKind::Announcement
        } else if channel.media {
            MarkKind::Media
        } else if channel.stage {
            MarkKind::Stage
        } else {
            MarkKind::Plain
        },
        private: server.private(channel),
        age_restricted: channel.nsfw,
    }
}

#[cfg(feature = "discord")]
fn thread_room(
    server: &MarkedServer,
    thread: MarkedChannel<'_>,
    parent: &ChatRoom,
    me: &str,
    premium: u8,
    names: &selixyyap_discord::message::Names,
) -> ChatRoom {
    ChatRoom {
        thread_owner: thread
            .thread
            .as_deref()
            .and_then(|details| details.owner.as_deref())
            .map(|user| thread_person(server, names, user)),
        id: room_id(&server.id, &thread.id),
        network: Network::Discord,
        capabilities: Network::Discord.capabilities(),
        name: thread.name.clone(),
        direct: false,
        voice: false,
        encrypted: false,
        members: 0,
        unread: u64::from(thread.marks.unread),
        mentions: thread.marks.mentions,
        muted: thread.marks.muted,
        last_read: read_item(thread.marks.last_read),
        locked: false,
        join_locked: false,
        read_only: thread.marks.access == Access::Locked,
        reacts: reacts(server, &thread, me),
        slowed: server.slowed(&thread, me, &server.marks.roles),
        timed_out_until: server.my_timeout.as_ref().map(|timeout| timeout.until),
        category: parent.category.clone(),
        category_id: parent.category_id.clone(),
        request: false,
        person: None,
        people: vec![],
        ringing: vec![],
        incoming: false,
        avatar: None,
        decoration: None,
        nameplate: None,
        style: None,
        presence: None,
        activity: None,
        activities: Default::default(),
        upload_limit: selixyyap_discord::api::upload_limit(premium, Some(server.premium_tier)),
        parent: Some(parent.id.clone()),
        forum: false,
        mark: Default::default(),
        unlisted: parent.unlisted,
        tag: None,
        official: false,
        empty: false,
        preview: None,
        voice_started: None,
        group: Default::default(),
        last_activity: None,
    }
}

#[cfg(feature = "discord")]
pub struct Pictures {
    batches: u64,
    loads: Arc<PictureLoads>,
    prefetch: Arc<Prefetch>,
    prefetch_started: bool,
    tasks: JoinSet<()>,
}

#[cfg(feature = "discord")]
struct PictureLoads {
    turns: Arc<Turns>,
    buffers: Arc<Turns>,
    decodes: Arc<Turns>,
    backoff: Mutex<Backoff>,
    pending: Arc<Mutex<HashMap<String, Waiting>>>,
    failed: Mutex<HashSet<String>>,
}

#[cfg(feature = "discord")]
struct Waiting {
    batch: Arc<AtomicU64>,
    cancel: AbortHandle,
    events: Option<UnboundedSender<Event>>,
}

#[cfg(feature = "discord")]
#[derive(Default)]
struct Prefetch {
    queue: Mutex<PrefetchQueue>,
    ready: Notify,
}

#[cfg(feature = "discord")]
#[derive(Default)]
struct PrefetchQueue {
    urls: VecDeque<Arc<str>>,
    queued: HashSet<Arc<str>>,
}

#[cfg(feature = "discord")]
pub(crate) fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(feature = "discord")]
struct Turns {
    state: Mutex<TurnState>,
}

#[cfg(feature = "discord")]
struct TurnState {
    free: usize,
    waiting: Vec<TurnWaiter>,
}

#[cfg(feature = "discord")]
struct TurnWaiter {
    identity: Arc<()>,
    batch: Arc<AtomicU64>,
    ready: tokio::sync::oneshot::Sender<Turn>,
}

#[cfg(feature = "discord")]
struct QueuedTurn {
    turns: Arc<Turns>,
    identity: Arc<()>,
}

#[cfg(feature = "discord")]
impl Drop for QueuedTurn {
    fn drop(&mut self) {
        self.turns
            .state()
            .waiting
            .retain(|wait| !Arc::ptr_eq(&wait.identity, &self.identity));
    }
}

#[cfg(feature = "discord")]
struct Turn(Option<Arc<Turns>>);

#[cfg(feature = "discord")]
impl Turns {
    fn new(turns: usize) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(TurnState {
                free: turns,
                waiting: Vec::new(),
            }),
        })
    }

    fn state(&self) -> std::sync::MutexGuard<'_, TurnState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    async fn take(self: &Arc<Self>, batch: &Arc<AtomicU64>) -> Option<Turn> {
        let (queued, waiting) = {
            let mut state = self.state();
            if state.free > 0 {
                state.free -= 1;
                return Some(Turn(Some(self.clone())));
            }
            let (ready, waiting) = tokio::sync::oneshot::channel();
            let identity = Arc::new(());
            state.waiting.push(TurnWaiter {
                identity: identity.clone(),
                batch: batch.clone(),
                ready,
            });
            (
                QueuedTurn {
                    turns: self.clone(),
                    identity,
                },
                waiting,
            )
        };
        let turn = waiting.await.ok();
        drop(queued);
        turn
    }
}

#[cfg(feature = "discord")]
impl Drop for Turn {
    fn drop(&mut self) {
        let Some(turns) = self.0.take() else { return };
        let mut state = turns.state();
        let batch = |waiting: &TurnWaiter| waiting.batch.load(Ordering::Relaxed);
        while let Some(newest) = state.waiting.iter().map(batch).max() {
            let next = state
                .waiting
                .iter()
                .position(|waiting| batch(waiting) == newest)
                .expect("the newest batch waits");
            let waiting = state.waiting.remove(next);
            match waiting.ready.send(Turn(Some(turns.clone()))) {
                Ok(()) => return,
                Err(mut turn) => {
                    drop(turn.0.take());
                }
            }
        }
        state.free += 1;
    }
}

#[cfg(feature = "discord")]
#[derive(Debug, Default)]
struct Backoff {
    wait: Duration,
    until: Option<Instant>,
}

#[cfg(feature = "discord")]
impl Backoff {
    fn until(&self, now: Instant) -> Option<Instant> {
        self.until.filter(|until| *until > now)
    }

    fn failed(&mut self, started: Instant, now: Instant) {
        if self.until.is_some_and(|until| until > started) {
            return;
        }
        self.wait = (self.wait * 2).clamp(FIRST_WAIT, LAST_WAIT);
        self.until = Some(now + self.wait.mul_f64(rand::random_range(0.5..1.0)));
    }

    fn succeeded(&mut self) {
        *self = Self::default();
    }
}

#[cfg(feature = "discord")]
impl Pictures {
    pub fn new() -> Self {
        Self {
            batches: 0,
            loads: PictureLoads::new(),
            prefetch: Arc::default(),
            prefetch_started: false,
            tasks: JoinSet::new(),
        }
    }

    pub fn prefetch(&mut self, discord: &Discord, urls: Vec<String>) {
        while self.tasks.try_join_next().is_some() {}
        self.prefetch.enqueue(&self.loads, urls);
        self.start_prefetch(discord);
    }

    fn start_prefetch(&mut self, discord: &Discord) {
        if !self.prefetch_started {
            self.prefetch_started = true;
            for _ in 0..PREFETCH_WORKERS {
                let (discord, loads, prefetch) =
                    (discord.clone(), self.loads.clone(), self.prefetch.clone());
                self.tasks.spawn(async move {
                    prefetch.run(&discord, &loads).await;
                });
            }
        }
    }

    pub fn fetch(
        &mut self,
        discord: &Discord,
        urls: Vec<String>,
        events: &UnboundedSender<Event>,
    ) {
        while self.tasks.try_join_next().is_some() {}
        self.batches += 1;
        for url in urls {
            if url.contains("/emojis/") {
                self.start_prefetch(discord);
            }
            let Some((pending, registration)) =
                self.loads.register(url, self.batches, Some(events.clone()))
            else {
                continue;
            };
            let (discord, loads) = (discord.clone(), self.loads.clone());
            self.tasks.spawn(async move {
                let _ = Abortable::new(loads.fetch(&discord, pending), registration).await;
            });
        }
    }

    pub fn cancel(&mut self, urls: &[String]) {
        while self.tasks.try_join_next().is_some() {}
        for url in urls {
            let waiting = {
                let mut pending = locked(&self.loads.pending);
                if pending
                    .get(url)
                    .is_some_and(|waiting| waiting.events.is_some())
                {
                    pending.remove(url)
                } else {
                    None
                }
            };
            if let Some(waiting) = waiting {
                waiting.cancel.abort();
                if url.contains("/emojis/") {
                    self.prefetch.enqueue(&self.loads, vec![url.clone()]);
                }
            }
        }
    }
}

#[cfg(feature = "discord")]
impl PictureLoads {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            turns: Turns::new(PARALLEL_DOWNLOADS),
            buffers: Turns::new(PARALLEL_BUFFERS),
            decodes: Turns::new(PARALLEL_DECODES),
            backoff: Mutex::default(),
            pending: Arc::default(),
            failed: Mutex::default(),
        })
    }

    fn register(
        &self,
        url: String,
        batch: u64,
        events: Option<UnboundedSender<Event>>,
    ) -> Option<(Pending, AbortRegistration)> {
        let mut pending = locked(&self.pending);
        if let Some(waiting) = pending.get_mut(&url) {
            if events.is_some() {
                waiting.batch.store(batch, Ordering::Relaxed);
                waiting.events = events;
            }
            return None;
        }
        if locked(&self.failed).contains(&url) {
            return None;
        }
        let batch = Arc::new(AtomicU64::new(batch));
        let (cancel, registration) = AbortHandle::new_pair();
        pending.insert(
            url.clone(),
            Waiting {
                batch: batch.clone(),
                cancel,
                events,
            },
        );
        Some((
            Pending {
                url,
                batch,
                pending: self.pending.clone(),
            },
            registration,
        ))
    }

    async fn fetch(&self, discord: &Discord, pending: Pending) {
        let Some(reading) = self.buffers.take(&pending.batch).await else {
            return;
        };
        let (data, buffer) = match discord.kept_picture(&pending.url, MAX_PICTURE_BYTES).await {
            Some(kept) => {
                tracing::trace!(url = %pending.url, bytes = kept.len(), "read a Discord picture from cache");
                (kept, Some(reading))
            }
            None => {
                drop(reading);
                match download(
                    discord,
                    &pending.url,
                    &self.turns,
                    &pending.batch,
                    &self.backoff,
                )
                .await
                {
                    Ok(data) => (data, None),
                    Err(for_good) => {
                        if for_good && pending.events().is_some() {
                            locked(&self.failed).insert(pending.url.clone());
                        }
                        return;
                    }
                }
            }
        };
        if pending.events().is_none() {
            tracing::debug!(url = %pending.url, bytes = data.len(), "prefetched a picture");
            return;
        }
        let buffer = match buffer {
            Some(buffer) => buffer,
            None => match self.buffers.take(&pending.batch).await {
                Some(buffer) => buffer,
                None => return,
            },
        };
        let (width, height) = if pending.url.contains("/banners/") {
            BANNER_SIZE
        } else if pending.url.ends_with(chat::EFFECT_PICTURE) {
            EFFECT_SIZE
        } else if is_frame_layer(&pending.url) {
            FRAME_SIZE
        } else if pending.url.contains("/collectibles-shop/") {
            COLLECTIBLE_SIZE
        } else if pending.url.contains("/badge-icons/") {
            (BADGE_SIZE, BADGE_SIZE)
        } else {
            (PICTURE_SIZE, PICTURE_SIZE)
        };
        let Some(decoding) = self.decodes.take(&pending.batch).await else {
            return;
        };
        let address = pending.url.clone();
        let decoded = tokio::task::spawn_blocking(move || {
            let (_buffer, _decoding) = (buffer, decoding);
            let decode = if selixyyap_discord::ready::is_asset_svg(&address) {
                chat::decode_svg
            } else {
                chat::decode_picture
            };
            decode(&data, width, height).map(|picture| read_kept(&address, picture))
        })
        .await;
        match decoded {
            Ok(Some(picture)) => pending.show(picture),
            _ => {
                tracing::debug!(url = %pending.url, "could not decode a Discord picture");
                locked(&self.failed).insert(pending.url.clone());
            }
        }
    }
}

#[cfg(feature = "discord")]
impl Prefetch {
    fn enqueue(&self, loads: &PictureLoads, urls: Vec<String>) {
        {
            let mut queue = locked(&self.queue);
            let pending = locked(&loads.pending);
            let failed = locked(&loads.failed);
            for url in urls {
                if !pending.contains_key(&url) && !failed.contains(&url) {
                    let url: Arc<str> = url.into();
                    if queue.queued.insert(url.clone()) {
                        queue.urls.push_back(url);
                    }
                }
            }
        }
        self.ready.notify_waiters();
    }

    fn next(&self, loads: &PictureLoads) -> Option<(Pending, AbortRegistration)> {
        let mut queue = locked(&self.queue);
        while let Some(url) = queue.urls.pop_front() {
            queue.queued.remove(&url);
            if let Some(job) = loads.register(url.to_string(), 0, None) {
                return Some(job);
            }
        }
        None
    }

    async fn run(&self, discord: &Discord, loads: &PictureLoads) {
        loop {
            let ready = self.ready.notified();
            tokio::pin!(ready);
            ready.as_mut().enable();
            if let Some((pending, registration)) = self.next(loads) {
                let _ = Abortable::new(loads.fetch(discord, pending), registration).await;
            } else {
                ready.await;
            }
        }
    }
}

#[cfg(feature = "discord")]
struct Pending {
    url: String,
    batch: Arc<AtomicU64>,
    pending: Arc<Mutex<HashMap<String, Waiting>>>,
}

#[cfg(feature = "discord")]
impl Pending {
    fn events(&self) -> Option<UnboundedSender<Event>> {
        let mut pending = locked(&self.pending);
        let waiting = pending.get(&self.url)?;
        if !Arc::ptr_eq(&waiting.batch, &self.batch) {
            return None;
        }
        let events = waiting.events.clone();
        if events.is_none() {
            pending.remove(&self.url);
        }
        events
    }

    fn show(&self, picture: chat::Picture) {
        let pending = locked(&self.pending);
        if let Some(waiting) = pending.get(&self.url)
            && Arc::ptr_eq(&waiting.batch, &self.batch)
            && let Some(events) = &waiting.events
        {
            let _ = events.send(Event::Picture {
                url: self.url.clone(),
                picture: Arc::new(picture),
            });
        }
    }
}

#[cfg(feature = "discord")]
impl Drop for Pending {
    fn drop(&mut self) {
        let mut pending = locked(&self.pending);
        if pending
            .get(&self.url)
            .is_some_and(|waiting| Arc::ptr_eq(&waiting.batch, &self.batch))
        {
            pending.remove(&self.url);
        }
    }
}

#[cfg(feature = "discord")]
async fn download_turn(
    turns: &Arc<Turns>,
    batch: &Arc<AtomicU64>,
    backoff: &Mutex<Backoff>,
) -> Option<Turn> {
    loop {
        let until = locked(backoff).until(Instant::now());
        if let Some(until) = until {
            tokio::time::sleep_until(until.into()).await;
            continue;
        }
        let turn = turns.take(batch).await?;
        let until = locked(backoff).until(Instant::now());
        if let Some(until) = until {
            drop(turn);
            tokio::time::sleep_until(until.into()).await;
        } else {
            return Some(turn);
        }
    }
}

#[cfg(feature = "discord")]
async fn download(
    discord: &Discord,
    url: &str,
    turns: &Arc<Turns>,
    batch: &Arc<AtomicU64>,
    backoff: &Mutex<Backoff>,
) -> Result<Vec<u8>, bool> {
    let mut tries = 0;
    loop {
        let turn = download_turn(turns, batch, backoff).await.ok_or(false)?;
        tries += 1;
        let started = Instant::now();
        let result = discord.download_now(url, MAX_PICTURE_BYTES).await;
        match result {
            Ok(data) => {
                locked(backoff).succeeded();
                return Ok(data);
            }
            Err(error) => {
                let retryable = selixyyap_discord::api::may_work_later(&error);
                if retryable {
                    locked(backoff).failed(started, Instant::now());
                }
                if retryable && tries < PICTURE_TRIES {
                    tracing::debug!(%error, %url, tries, "will download a Discord picture again");
                } else {
                    tracing::debug!(%error, %url, "could not download a Discord picture");
                    return Err(!retryable);
                }
            }
        }
        drop(turn);
    }
}

#[cfg(all(test, feature = "discord"))]
mod tests {
    use selixyyap_discord::{
        marked::ServerMarks,
        ready::{Channel, Server},
    };

    use super::*;

    #[test]
    fn a_frames_layers_decode_larger_than_a_decorations_still() {
        let cdn = "https://cdn.discordapp.com/media/v1/collectibles-shop";
        assert!(is_frame_layer(&format!("{cdn}/9/a/static")));
        assert!(!is_frame_layer(&format!("{cdn}/9/static")));
        assert!(!is_frame_layer(
            "https://cdn.discordapp.com/banners/1/a.png"
        ));
    }

    #[tokio::test]
    async fn cancelled_turn_waits_are_removed_independently_in_the_same_batch() {
        let turns = Turns::new(1);
        let batch = Arc::new(AtomicU64::new(1));
        let held = turns.take(&batch).await.unwrap();
        let mut first = Box::pin(turns.take(&batch));
        let mut second = Box::pin(turns.take(&batch));
        assert!(futures_util::poll!(&mut first).is_pending());
        assert!(futures_util::poll!(&mut second).is_pending());
        assert_eq!(turns.state().waiting.len(), 2);

        drop(first);
        assert_eq!(
            turns.state().waiting.len(),
            1,
            "cancellation removes its wait now"
        );
        let mut replacement = Box::pin(turns.take(&batch));
        assert!(futures_util::poll!(&mut replacement).is_pending());
        drop(second);
        assert_eq!(
            turns.state().waiting.len(),
            1,
            "the new wait has its own identity"
        );

        drop(held);
        drop(replacement.await.unwrap());
        assert!(turns.state().waiting.is_empty());
        assert_eq!(turns.state().free, 1);
        assert_eq!(Arc::strong_count(&turns), 1);
    }

    #[tokio::test]
    async fn cancelling_an_unread_granted_turn_returns_it() {
        let turns = Turns::new(1);
        let batch = Arc::new(AtomicU64::new(1));
        let held = turns.take(&batch).await.unwrap();
        let mut waiting = Box::pin(turns.take(&batch));
        assert!(futures_util::poll!(&mut waiting).is_pending());
        drop(held);
        assert!(
            turns.state().waiting.is_empty(),
            "the receiver now owns the turn"
        );
        assert_eq!(turns.state().free, 0);

        drop(waiting);
        assert_eq!(turns.state().free, 1);
        drop(turns.take(&batch).await.unwrap());
        assert_eq!(Arc::strong_count(&turns), 1);
    }

    #[tokio::test]
    async fn failed_turn_handoffs_do_not_leak_the_scheduler() {
        let turns = Turns::new(1);
        let batch = Arc::new(AtomicU64::new(1));
        let held = turns.take(&batch).await.unwrap();
        for _ in 0..256 {
            let (ready, receiver) = tokio::sync::oneshot::channel();
            drop(receiver);
            turns.state().waiting.push(TurnWaiter {
                identity: Arc::new(()),
                batch: batch.clone(),
                ready,
            });
        }
        let mut live = Box::pin(turns.take(&batch));
        assert!(futures_util::poll!(&mut live).is_pending());
        drop(held);
        drop(live.await.unwrap());
        assert!(turns.state().waiting.is_empty());
        assert_eq!(turns.state().free, 1);
        assert_eq!(Arc::strong_count(&turns), 1, "no forgotten handoff Arcs");
        let weak = Arc::downgrade(&turns);
        drop(turns);
        assert!(weak.upgrade().is_none(), "the scheduler can be destroyed");
    }

    #[tokio::test]
    async fn queued_downloads_recheck_backoff_without_holding_a_turn_asleep() {
        let turns = Turns::new(1);
        let batch = Arc::new(AtomicU64::new(1));
        let backoff = Mutex::new(Backoff::default());
        let held = turns.take(&batch).await.unwrap();
        let mut downloading = Box::pin(download_turn(&turns, &batch, &backoff));
        assert!(futures_util::poll!(&mut downloading).is_pending());
        assert_eq!(turns.state().waiting.len(), 1);

        locked(&backoff).until = Some(Instant::now() + Duration::from_secs(3600));
        drop(held);
        assert!(futures_util::poll!(&mut downloading).is_pending());
        assert!(turns.state().waiting.is_empty());
        assert_eq!(
            turns.state().free,
            1,
            "sleeping must release the network slot"
        );
        drop(turns.take(&batch).await.unwrap());
        drop(downloading);
        assert_eq!(Arc::strong_count(&turns), 1);
    }

    #[test]
    fn dropping_an_unpolled_picture_job_removes_its_registration() {
        let loads = PictureLoads::new();
        let (pending, registration) = loads.register("picture".into(), 1, None).unwrap();
        let job = Abortable::new(
            async move {
                let _pending = pending;
                std::future::pending::<()>().await;
            },
            registration,
        );
        assert_eq!(locked(&loads.pending).len(), 1);
        drop(job);
        assert!(locked(&loads.pending).is_empty());
    }

    #[tokio::test]
    async fn cancelling_before_first_poll_does_not_remove_a_replacement_picture() {
        let mut pictures = Pictures::new();
        let url = "picture".to_owned();
        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let (pending, registration) = pictures
            .loads
            .register(url.clone(), 1, Some(events.clone()))
            .unwrap();
        let old = Abortable::new(
            async move {
                let _pending = pending;
                panic!("a job cancelled before its first poll must not run");
            },
            registration,
        );
        pictures.cancel(std::slice::from_ref(&url));
        assert!(locked(&pictures.prefetch.queue).urls.is_empty());
        let (replacement, _registration) = pictures
            .loads
            .register(url.clone(), 2, Some(events))
            .unwrap();
        assert!(old.await.is_err());
        assert!(Arc::ptr_eq(
            &locked(&pictures.loads.pending)[&url].batch,
            &replacement.batch,
        ));
        drop(replacement);
        assert!(locked(&pictures.loads.pending).is_empty());
    }

    #[test]
    fn prefetch_deduplicates_queued_active_and_foreground_urls() {
        let loads = PictureLoads::new();
        let prefetch = Prefetch::default();
        let urls: Vec<_> = (0..1000).map(|n| format!("picture-{n}")).collect();
        prefetch.enqueue(&loads, urls.clone());
        prefetch.enqueue(&loads, urls.clone());
        assert_eq!(locked(&prefetch.queue).urls.len(), urls.len());
        assert!(
            locked(&loads.pending).is_empty(),
            "queued URLs are not tasks"
        );

        let mut active = Vec::new();
        for _ in 0..PREFETCH_WORKERS {
            active.push(prefetch.next(&loads).unwrap());
        }
        prefetch.enqueue(&loads, urls.clone());
        assert_eq!(locked(&loads.pending).len(), PREFETCH_WORKERS);
        assert_eq!(
            locked(&prefetch.queue).urls.len(),
            urls.len() - PREFETCH_WORKERS
        );
        assert!(
            active
                .iter()
                .all(|(job, _)| job.batch.load(Ordering::Relaxed) == 0)
        );

        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let (foreground, _registration) = loads
            .register(urls[PREFETCH_WORKERS].clone(), 1, Some(events))
            .unwrap();
        let (next, _registration) = prefetch.next(&loads).unwrap();
        assert_eq!(next.url, urls[PREFETCH_WORKERS + 1]);
        assert_eq!(foreground.batch.load(Ordering::Relaxed), 1);
        drop((active, foreground, next));
        assert!(locked(&loads.pending).is_empty());
    }

    #[test]
    fn foreground_promotes_active_prefetch_without_a_second_job() {
        let loads = PictureLoads::new();
        let prefetch = Prefetch::default();
        let url = "picture".to_owned();
        prefetch.enqueue(&loads, vec![url.clone()]);
        let (active, _registration) = prefetch.next(&loads).unwrap();
        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        assert!(
            loads
                .register(url.clone(), 7, Some(events.clone()))
                .is_none()
        );
        assert_eq!(active.batch.load(Ordering::Relaxed), 7);
        assert_eq!(locked(&loads.pending).len(), 1);
        assert!(active.events().unwrap().same_channel(&events));

        prefetch.enqueue(&loads, vec![url.clone(), url.clone()]);
        assert!(prefetch.next(&loads).is_none());
        assert!(loads.register(url, 0, None).is_none());
        assert_eq!(active.batch.load(Ordering::Relaxed), 7);
        drop(active);
        assert!(locked(&loads.pending).is_empty());
    }

    #[tokio::test]
    async fn cancelled_promoted_prefetch_requeues_and_can_be_promoted_again() {
        let mut pictures = Pictures::new();
        let url = "https://cdn.discordapp.com/emojis/5.png?size=64".to_owned();
        pictures
            .prefetch
            .enqueue(&pictures.loads, vec![url.clone()]);
        let (obsolete, registration) = pictures.prefetch.next(&pictures.loads).unwrap();
        let (events, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        assert!(
            pictures
                .loads
                .register(url.clone(), 7, Some(events.clone()))
                .is_none()
        );
        assert_eq!(obsolete.batch.load(Ordering::Relaxed), 7);

        pictures.cancel(&[url.clone(), url.clone()]);
        assert!(locked(&pictures.loads.pending).is_empty());
        assert_eq!(locked(&pictures.prefetch.queue).urls.len(), 1);
        assert_eq!(locked(&pictures.prefetch.queue).queued.len(), 1);
        let (warming, _registration) = pictures.prefetch.next(&pictures.loads).unwrap();
        assert_eq!(warming.batch.load(Ordering::Relaxed), 0);
        let warming_cancel = locked(&pictures.loads.pending)[&url].cancel.clone();

        pictures.cancel(&[url.clone(), url.clone()]);
        pictures
            .prefetch
            .enqueue(&pictures.loads, vec![url.clone(), url.clone()]);
        assert!(!warming_cancel.is_aborted());
        assert!(pictures.prefetch.next(&pictures.loads).is_none());
        assert_eq!(locked(&pictures.loads.pending).len(), 1);
        assert!(
            pictures
                .loads
                .register(url.clone(), 8, Some(events.clone()))
                .is_none()
        );
        assert_eq!(warming.batch.load(Ordering::Relaxed), 8);
        assert!(warming.events().unwrap().same_channel(&events));

        obsolete.show(chat::Picture::default());
        assert!(receiver.try_recv().is_err());
        assert!(obsolete.events().is_none());
        let old = Abortable::new(
            async move {
                let _pending = obsolete;
                panic!("the cancelled job must not run");
            },
            registration,
        );
        assert!(old.await.is_err());
        assert!(Arc::ptr_eq(
            &locked(&pictures.loads.pending)[&url].batch,
            &warming.batch,
        ));
        assert_eq!(locked(&pictures.loads.pending).len(), 1);
        warming.show(chat::Picture::default());
        assert!(
            matches!(receiver.try_recv(), Ok(Event::Picture { url: shown, .. }) if shown == url)
        );
        drop(warming);
        assert!(locked(&pictures.loads.pending).is_empty());
    }

    #[test]
    fn cancelled_foreground_requeues_prefetch_skipped_while_it_owned_the_url() {
        let mut pictures = Pictures::new();
        let url = "https://cdn.discordapp.com/emojis/6.png?size=64".to_owned();
        pictures
            .prefetch
            .enqueue(&pictures.loads, vec![url.clone()]);
        let (events, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        let (obsolete, _registration) = pictures
            .loads
            .register(url.clone(), 1, Some(events))
            .unwrap();
        assert!(pictures.prefetch.next(&pictures.loads).is_none());
        assert!(locked(&pictures.prefetch.queue).urls.is_empty());
        assert!(locked(&pictures.prefetch.queue).queued.is_empty());
        pictures
            .prefetch
            .enqueue(&pictures.loads, vec![url.clone(), url.clone()]);
        assert!(locked(&pictures.prefetch.queue).urls.is_empty());

        pictures.cancel(&[url.clone(), url.clone()]);
        assert!(locked(&pictures.loads.pending).is_empty());
        assert_eq!(locked(&pictures.prefetch.queue).urls.len(), 1);
        let (warming, _registration) = pictures.prefetch.next(&pictures.loads).unwrap();
        assert_eq!(warming.batch.load(Ordering::Relaxed), 0);
        assert_eq!(locked(&pictures.loads.pending).len(), 1);
        obsolete.show(chat::Picture::default());
        assert!(receiver.try_recv().is_err());
        drop(obsolete);
        assert!(Arc::ptr_eq(
            &locked(&pictures.loads.pending)[&url].batch,
            &warming.batch,
        ));

        let warming_cancel = locked(&pictures.loads.pending)[&url].cancel.clone();
        pictures.cancel(&[url.clone(), url.clone()]);
        pictures
            .prefetch
            .enqueue(&pictures.loads, vec![url.clone(), url]);
        assert!(!warming_cancel.is_aborted());
        assert!(pictures.prefetch.next(&pictures.loads).is_none());
        assert_eq!(locked(&pictures.loads.pending).len(), 1);
        warming.show(chat::Picture::default());
        assert!(receiver.try_recv().is_err());
        assert!(warming.events().is_none());
        drop(warming);
        assert!(locked(&pictures.loads.pending).is_empty());
        assert!(locked(&pictures.prefetch.queue).urls.is_empty());
    }

    #[test]
    fn foreground_arriving_as_prefetch_finishes_gets_a_new_cache_read() {
        let loads = PictureLoads::new();
        let url = "picture".to_owned();
        let (finished, _registration) = loads.register(url.clone(), 0, None).unwrap();
        assert!(finished.events().is_none());
        assert!(locked(&loads.pending).is_empty());

        let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
        let (foreground, _registration) = loads.register(url.clone(), 1, Some(events)).unwrap();
        drop(finished);
        assert!(Arc::ptr_eq(
            &locked(&loads.pending)[&url].batch,
            &foreground.batch
        ));
        assert!(
            foreground.events().is_some(),
            "foreground was not lost at completion"
        );
        drop(foreground);
        assert!(locked(&loads.pending).is_empty());
    }

    #[tokio::test]
    async fn encoded_buffer_budget_is_separate_from_download_and_decode_slots() {
        assert_eq!(PREFETCH_WORKERS, 16);
        assert_eq!(PARALLEL_BUFFERS, 20);
        let loads = PictureLoads::new();
        let batch = Arc::new(AtomicU64::new(1));
        let mut buffers = Vec::new();
        for _ in 0..PARALLEL_BUFFERS {
            buffers.push(loads.buffers.take(&batch).await.unwrap());
        }
        let mut queued = Box::pin(loads.buffers.take(&batch));
        assert!(futures_util::poll!(&mut queued).is_pending());
        assert_eq!(loads.turns.state().free, PARALLEL_DOWNLOADS);
        assert_eq!(loads.decodes.state().free, PARALLEL_DECODES);
        drop(buffers.pop());
        drop(queued.await.unwrap());
        drop(buffers);
        assert_eq!(loads.buffers.state().free, PARALLEL_BUFFERS);
    }

    #[tokio::test]
    async fn download_turns_go_to_the_newest_batch_in_its_order() {
        let turns = Turns::new(1);
        let held = turns
            .take(&Arc::new(AtomicU64::new(0)))
            .await
            .expect("one is free");
        let order = Arc::new(Mutex::new(Vec::new()));
        let mut waits = Vec::new();
        for (n, batch) in [(0, 1), (1, 1), (2, 2), (3, 2), (4, 2)] {
            let (taking, order) = (turns.clone(), order.clone());
            waits.push(tokio::spawn(async move {
                let turn = taking.take(&Arc::new(AtomicU64::new(batch))).await;
                order.lock().unwrap().push(n);
                drop(turn);
            }));
            while turns.state().waiting.len() <= n {
                tokio::task::yield_now().await;
            }
        }
        waits[3].abort();
        let _ = (&mut waits[3]).await;
        drop(held);
        for (n, wait) in waits.into_iter().enumerate() {
            if n != 3 {
                wait.await.unwrap();
            }
        }
        assert_eq!(
            *order.lock().unwrap(),
            [2, 4, 0, 1],
            "the newer batch first, each in its order, past the one gone"
        );
        assert_eq!(turns.state().free, 1, "the turn is back");
    }

    #[tokio::test]
    async fn a_wait_moved_to_a_newer_batch_goes_with_it() {
        let turns = Turns::new(1);
        let held = turns
            .take(&Arc::new(AtomicU64::new(0)))
            .await
            .expect("one is free");
        let order = Arc::new(Mutex::new(Vec::new()));
        let batches: Vec<_> = [1, 2, 2]
            .into_iter()
            .map(|batch| Arc::new(AtomicU64::new(batch)))
            .collect();
        let mut waits = Vec::new();
        for (n, batch) in batches.iter().enumerate() {
            let (taking, order, batch) = (turns.clone(), order.clone(), batch.clone());
            waits.push(tokio::spawn(async move {
                let turn = taking.take(&batch).await;
                order.lock().unwrap().push(n);
                drop(turn);
            }));
            while turns.state().waiting.len() <= n {
                tokio::task::yield_now().await;
            }
        }
        batches[0].store(3, Ordering::Relaxed);
        drop(held);
        for wait in waits {
            wait.await.unwrap();
        }
        assert_eq!(*order.lock().unwrap(), [0, 1, 2]);
    }

    fn marked(server: Server, marks: &[(&str, ChannelMarks)]) -> MarkedServer {
        MarkedServer::marked(server, ServerMarks::default(), |channel| {
            marks
                .iter()
                .find(|(id, _)| *id == channel.id)
                .map_or_else(ChannelMarks::default, |(_, marks)| *marks)
        })
    }

    fn with_threads(mut server: Server, threads: Vec<(Channel, ChannelMarks)>) -> MarkedServer {
        let marks: Vec<(String, ChannelMarks)> = threads
            .iter()
            .map(|(thread, marks)| (thread.id.clone(), *marks))
            .collect();
        server.threads = threads.into_iter().map(|(thread, _)| thread).collect();
        let marks: Vec<(&str, ChannelMarks)> = marks
            .iter()
            .map(|(id, marks)| (id.as_str(), *marks))
            .collect();
        marked(server, &marks)
    }

    #[test]
    fn picture_downloads_back_off_together() {
        let now = Instant::now();
        let mut backoff = Backoff::default();
        assert_eq!(backoff.until(now), None);
        backoff.failed(now, now);
        let first = backoff.until(now).expect("a wait");
        assert!(first >= now + FIRST_WAIT / 2 && first <= now + FIRST_WAIT);
        backoff.failed(now, now + Duration::from_secs(1));
        assert_eq!(backoff.until(now), Some(first));
        backoff.failed(first, first);
        assert_eq!(backoff.wait, FIRST_WAIT * 2);
        for _ in 0..10 {
            let until = backoff.until.unwrap();
            backoff.failed(until, until);
        }
        assert_eq!(backoff.wait, LAST_WAIT);
        backoff.succeeded();
        assert_eq!(backoff.until(now), None);
        assert_eq!(backoff.wait, Duration::ZERO);
    }

    #[test]
    fn lists_channels_by_category() {
        let channel = |id: &str, parent: Option<&str>, position| Channel {
            id: id.into(),
            name: id.into(),
            parent: parent.map(Into::into),
            position,
            ..Default::default()
        };
        let server = Server {
            id: "10".into(),
            text_channels: vec![
                channel("21", None, 5),
                channel("22", Some("2"), 0),
                channel("23", Some("1"), 0),
            ],
            voice_channels: vec![channel("31", Some("1"), 0), channel("32", None, 0)],
            categories: [("1", "Talk", 1), ("2", "Games", 2)]
                .map(|(id, name, position)| {
                    let category = selixyyap_discord::ready::Category {
                        name: name.into(),
                        position,
                        ..Default::default()
                    };
                    (id.to_owned(), category)
                })
                .into_iter()
                .collect::<std::collections::HashMap<_, _>>()
                .into(),
            ..Default::default()
        };
        let snapshot = Snapshot {
            servers: vec![MarkedServer::from(server)],
            ..Default::default()
        };
        let (rooms, _) = index(&snapshot, false);
        let listed: Vec<_> = rooms
            .iter()
            .map(|room| (room.name.as_str(), room.category.as_str()))
            .collect();
        assert_eq!(
            listed,
            [
                ("21", ""),
                ("32", ""),
                ("23", "Talk"),
                ("31", "Talk"),
                ("22", "Games")
            ]
        );
    }

    #[test]
    fn lists_threads_under_their_channel() {
        let thread = |id: &str, parent: &str, joined, archived, access| {
            let thread = Channel {
                id: id.into(),
                name: format!("thread {id}"),
                parent: Some(parent.into()),
                thread: Some(Box::new(selixyyap_discord::ready::Thread {
                    joined,
                    archived,
                    ..Default::default()
                })),
                ..Default::default()
            };
            let marks = ChannelMarks {
                access,
                unread: true,
                ..Default::default()
            };
            (thread, marks)
        };
        let channel = |id: &str| Channel {
            id: id.into(),
            name: id.into(),
            parent: Some("1".into()),
            ..Default::default()
        };
        let server = Server {
            id: "10".into(),
            text_channels: vec![channel("21"), channel("22")],
            categories: Arc::new(
                [(
                    "1".to_owned(),
                    selixyyap_discord::ready::Category {
                        name: "Talk".into(),
                        ..Default::default()
                    },
                )]
                .into(),
            ),
            ..Default::default()
        };
        let server = with_threads(
            server,
            vec![
                thread("44", "21", true, false, Access::Join),
                thread("43", "21", true, true, Access::Join),
                thread("42", "22", false, false, Access::Join),
                thread("41", "22", true, false, Access::Hidden),
                thread("40", "22", true, false, Access::Locked),
            ],
        );
        let first = Snapshot {
            servers: vec![server],
            ..Default::default()
        };
        let listed = |rooms: &[Arc<ChatRoom>]| -> Vec<(String, Option<String>, bool)> {
            rooms
                .iter()
                .map(|room| (room.name.clone(), room.parent.clone(), room.read_only))
                .collect()
        };
        let parent = |id: &str| Some(room_id("10", id));
        let (rooms, servers) = index(&first, false);
        assert_eq!(
            listed(&rooms),
            [
                ("21".into(), None, false),
                ("thread 44".into(), parent("21"), false),
                ("22".into(), None, false),
                ("thread 40".into(), parent("22"), true),
            ]
        );
        assert_eq!(rooms[1].category, "Talk");
        assert!(rooms[1].unread > 0);
        assert_eq!(servers[0].channels.len(), 4);
        let viewing = Snapshot {
            viewing: vec!["42".into()],
            ..first.clone()
        };
        let mut kept = Index::default();
        let (mut rooms, mut servers) = (Vec::new(), Vec::new());
        kept.update_into(&first, false, &mut rooms, &mut servers);
        kept.update_into(&viewing, false, &mut rooms, &mut servers);
        assert_eq!(rooms[3].name, "thread 42");
        assert_eq!(
            (rooms[4].name.as_str(), rooms[4].parent.clone()),
            ("thread 40", parent("22"))
        );
        assert!((rooms, servers) == index(&viewing, false));
    }

    #[test]
    fn a_quiet_thread_lists_only_while_unread_mentioned_or_on_screen() {
        let thread = |id: &str, unread, muted, mentions| {
            let thread = Channel {
                id: id.into(),
                name: format!("thread {id}"),
                parent: Some("21".into()),
                thread: Some(Box::new(selixyyap_discord::ready::Thread {
                    joined: true,
                    ..Default::default()
                })),
                ..Default::default()
            };
            let marks = ChannelMarks {
                unread,
                muted,
                mentions,
                quiet: id != "45",
                ..Default::default()
            };
            (thread, marks)
        };
        let server = Server {
            id: "10".into(),
            text_channels: vec![Channel {
                id: "21".into(),
                name: "21".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let server = with_threads(
            server,
            vec![
                thread("45", false, false, 0),
                thread("44", true, false, 0),
                thread("43", true, true, 1),
                thread("42", false, false, 0),
                thread("41", true, true, 0),
            ],
        );
        let snapshot = Snapshot {
            servers: vec![server],
            ..Default::default()
        };
        let names = |snapshot: &Snapshot| -> Vec<String> {
            index(snapshot, false)
                .0
                .into_iter()
                .map(|room| room.name.clone())
                .collect()
        };
        assert_eq!(
            names(&snapshot),
            ["21", "thread 45", "thread 44", "thread 43"]
        );
        let viewing = Snapshot {
            viewing: vec!["42".into()],
            ..snapshot
        };
        assert_eq!(
            names(&viewing),
            ["21", "thread 45", "thread 44", "thread 43", "thread 42"]
        );
    }

    #[test]
    fn a_kept_index_lists_what_a_new_one_would() {
        let channel = |id: &str| Channel {
            id: id.into(),
            name: id.into(),
            ..Default::default()
        };
        let server = |id: &str, text: &str, voice: &str| {
            MarkedServer::from(Server {
                id: id.into(),
                name: id.into(),
                text_channels: vec![channel(text)],
                voice_channels: vec![channel(voice)],
                ..Default::default()
            })
        };
        let ann = selixyyap_discord::service::VoiceMember {
            user_id: "2".into(),
            name: "Ann".into(),
            avatar: "ann.png".into(),
            muted: false,
            deafened: false,
            streaming: false,
            video: false,
            elsewhere: false,
            server_muted: false,
            server_deafened: false,
        };
        let first = Snapshot {
            servers: vec![server("10", "11", "12"), server("20", "21", "22")],
            ..Default::default()
        };
        let unread = marked(
            (*first.servers[1].server).clone(),
            &[(
                "21",
                ChannelMarks {
                    unread: true,
                    ..Default::default()
                },
            )],
        );
        let changes = [
            Snapshot {
                voice: [("12".to_owned(), vec![ann.clone()])].into(),
                ..first.clone()
            },
            Snapshot {
                voice: [("12".to_owned(), vec![ann])].into(),
                listed: Some(("21".into(), 7)),
                ..first.clone()
            },
            Snapshot {
                servers: vec![unread],
                ..first.clone()
            },
            Snapshot {
                folders: vec![selixyyap_discord::settings::Folder {
                    id: "7".into(),
                    name: Some("Games".into()),
                    color: Some(0x5865f2),
                    servers: vec!["10".into(), "20".into()],
                }],
                ..first.clone()
            },
            first.clone(),
        ];
        let mut kept = Index::default();
        let (mut rooms, mut servers) = (Vec::new(), Vec::new());
        kept.update_into(&first, false, &mut rooms, &mut servers);
        for snapshot in &changes {
            kept.update_into(snapshot, false, &mut rooms, &mut servers);
            let (new_rooms, new_servers) = index(snapshot, false);
            assert!(rooms == new_rooms && servers == new_servers);
            let folders: Vec<_> = servers
                .iter()
                .map(|server| server.folder.as_ref().map(|folder| folder.id.as_str()))
                .collect();
            let foldered = !snapshot.folders.is_empty();
            assert_eq!(
                folders,
                [foldered.then_some("discord-folder:7"); 2][..servers.len()]
            );
        }
        assert_eq!(rooms.len(), 4);
    }

    #[test]
    fn rooms_that_stay_the_same_stay_shared() {
        let channel = |id: &str| Channel {
            id: id.into(),
            name: id.into(),
            ..Default::default()
        };
        let first = Snapshot {
            servers: vec![MarkedServer::from(Server {
                id: "10".into(),
                text_channels: vec![channel("11"), channel("12")],
                ..Default::default()
            })],
            ..Default::default()
        };
        let mut kept = Index::default();
        let (mut rooms, mut servers) = (Vec::new(), Vec::new());
        assert!(kept.update_into(&first, false, &mut rooms, &mut servers));
        let shared = |rooms: &[Arc<ChatRoom>], servers: &[Arc<ChatServer>], kept: &Index| {
            rooms
                .iter()
                .zip(kept.rooms())
                .all(|(a, b)| Arc::ptr_eq(a, b))
                && servers
                    .iter()
                    .zip(kept.servers())
                    .all(|(a, b)| Arc::ptr_eq(a, b))
        };
        assert!(shared(&rooms, &servers, &kept));
        assert!(!kept.update_into(&first, false, &mut rooms, &mut servers));
        let before = rooms.clone();
        let mut unread = first.servers[0].clone();
        Arc::make_mut(&mut unread.marks)
            .channel_mut(&unread.server, "11")
            .unwrap()
            .unread = true;
        let next = Snapshot {
            servers: vec![unread],
            ..first.clone()
        };
        assert!(kept.update_into(&next, false, &mut rooms, &mut servers));
        assert_eq!(rooms[0].unread, 1);
        assert!(!Arc::ptr_eq(&rooms[0], &before[0]));
        assert!(Arc::ptr_eq(&rooms[1], &before[1]));
        assert!(shared(&rooms, &servers, &kept));
    }

    #[test]
    fn dms_that_stay_the_same_stay_shared() {
        let dm = |id: &str| {
            Arc::new(Conversation {
                id: id.into(),
                name: id.into(),
                people: 2,
                ..Default::default()
            })
        };
        let first = Snapshot {
            conversations: vec![dm("20"), dm("30")],
            ..Default::default()
        };
        let mut kept = Index::default();
        let (mut rooms, mut servers) = (Vec::new(), Vec::new());
        assert!(kept.update_into(&first, false, &mut rooms, &mut servers));
        let before = rooms.clone();
        assert!(!kept.update_into(&first, false, &mut rooms, &mut servers));

        let unread = Arc::new(Conversation {
            unread: true,
            ..(*first.conversations[1]).clone()
        });
        let next = Snapshot {
            conversations: vec![unread, first.conversations[0].clone()],
            ..Default::default()
        };
        assert!(kept.update_into(&next, false, &mut rooms, &mut servers));
        assert_eq!(
            (rooms[0].id.as_str(), rooms[0].unread),
            ("discord:@me:30", 1)
        );
        assert!(Arc::ptr_eq(&rooms[1], &before[0]));

        let mut call = Snapshot {
            conversations: vec![next.conversations[1].clone()],
            ..Default::default()
        };
        call.voice.insert(
            "20".into(),
            vec![VoiceMember {
                user_id: "2".into(),
                name: "Ann".into(),
                avatar: String::new(),
                muted: false,
                deafened: false,
                server_muted: false,
                server_deafened: false,
                streaming: false,
                video: false,
                elsewhere: false,
            }],
        );
        assert!(kept.update_into(&call, false, &mut rooms, &mut servers));
        assert_eq!(rooms.len(), 1);
        assert_eq!(rooms[0].people.len(), 1);
        assert_eq!(kept.dm_sources.len(), 1);
    }

    #[test]
    fn reacting_follows_add_reactions_rather_than_sending() {
        use selixyyap_discord::ready::{
            Overwrite, Thread, Timeout,
            permission::{
                ADD_REACTIONS, READ_MESSAGE_HISTORY, SEND_MESSAGES, SEND_MESSAGES_IN_THREADS,
                VIEW_CHANNEL,
            },
        };
        let reader = VIEW_CHANNEL | READ_MESSAGE_HISTORY | ADD_REACTIONS;
        let everyone = |allow, deny| Overwrite {
            id: "10".into(),
            member: false,
            allow,
            deny,
        };
        let channel = |overwrites| Channel {
            id: "21".into(),
            overwrites: std::sync::Arc::new(overwrites),
            ..Default::default()
        };
        let server = |my_timeout| {
            marked(
                Server {
                    id: "10".into(),
                    roles: HashMap::from([("10".to_owned(), reader)]).into(),
                    my_timeout,
                    ..Default::default()
                },
                &[],
            )
        };
        let timed_out = server(Some(Timeout {
            user: "1".into(),
            until: u64::MAX,
        }));
        let server = server(None);
        let announcements = channel(vec![]);
        assert!(!server.may_send(&announcements, "1", &[]));
        assert_eq!(reacts(&server, &announcements, "1"), Reacts::Any);
        let no_reactions = channel(vec![everyone(SEND_MESSAGES, ADD_REACTIONS)]);
        assert_eq!(
            reacts(&server, &no_reactions, "1"),
            Reacts::Existing,
            "adding to a reaction there needs no Add Reactions"
        );
        let archived = |locked| Channel {
            thread: Some(Box::new(Thread {
                archived: true,
                locked,
                ..Default::default()
            })),
            ..channel(vec![everyone(SEND_MESSAGES | SEND_MESSAGES_IN_THREADS, 0)])
        };
        assert_eq!(reacts(&server, &archived(false), "1"), Reacts::Any);
        assert_eq!(
            reacts(&server, &archived(true), "1"),
            Reacts::None,
            "an archived thread that's locked takes none"
        );
        assert_eq!(
            reacts(&timed_out, &announcements, "1"),
            Reacts::None,
            "a timeout takes reacting away"
        );
    }

    #[test]
    fn a_busy_voice_channel_counts_from_when_its_call_started() {
        let channel = |id: &str| Channel {
            id: id.into(),
            name: id.into(),
            ..Default::default()
        };
        let ann = selixyyap_discord::service::VoiceMember {
            user_id: "2".into(),
            name: "Ann".into(),
            avatar: String::new(),
            muted: false,
            deafened: false,
            server_muted: false,
            server_deafened: false,
            streaming: false,
            video: false,
            elsewhere: false,
        };
        let snapshot = Snapshot {
            servers: vec![MarkedServer::marked(
                Server {
                    id: "10".into(),
                    name: "Test".into(),
                    voice_channels: vec![channel("11"), channel("12")],
                    ..Default::default()
                },
                ServerMarks::default(),
                |_| ChannelMarks {
                    access: Access::Join,
                    ..Default::default()
                },
            )],
            voice: [("11".to_owned(), vec![ann])].into(),
            voice_started: Arc::new([("11".to_owned(), 100), ("12".to_owned(), 50)].into()),
            ..Default::default()
        };
        let mut kept = Index::default();
        kept.update(&snapshot, false);
        let started = |kept: &Index| {
            kept.rooms()
                .map(|room| room.voice_started)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            started(&kept),
            [Some(100), None],
            "an empty channel has none"
        );

        let restarted = Snapshot {
            voice_started: Arc::new([("11".to_owned(), 200)].into()),
            ..snapshot.clone()
        };
        kept.update(&restarted, false);
        assert_eq!(started(&kept), [Some(200), None]);
    }

    #[test]
    fn lists_channels_under_their_server() {
        let channel = |id: &str| Channel {
            id: id.into(),
            name: id.into(),
            ..Default::default()
        };
        let access = |access| ChannelMarks {
            access,
            ..Default::default()
        };
        let snapshot = Snapshot {
            servers: vec![MarkedServer::marked(
                Server {
                    id: "10".into(),
                    name: "Test".into(),
                    text_channels: vec![channel("21"), channel("22"), channel("23")],
                    voice_channels: vec![channel("11"), channel("12"), channel("13")],
                    icon: Some("icon.png".into()),
                    ..Default::default()
                },
                ServerMarks::default(),
                |channel| match &channel.id[1..] {
                    "2" => access(Access::Locked),
                    "3" => access(Access::Hidden),
                    _ => access(Access::Join),
                },
            )],
            voice: [(
                "11".to_owned(),
                vec![selixyyap_discord::service::VoiceMember {
                    user_id: "2".into(),
                    name: "Ann".into(),
                    avatar: "ann.png".into(),
                    muted: true,
                    deafened: false,
                    streaming: true,
                    video: false,
                    elsewhere: false,
                    server_muted: false,
                    server_deafened: false,
                }],
            )]
            .into(),
            ..Default::default()
        };
        let snapshot = Snapshot {
            listed: Some(("21".into(), 4)),
            ..snapshot
        };
        let (rooms, servers) = index(&snapshot, false);
        assert_eq!(
            (rooms[0].members, rooms[1].members),
            (4, 0),
            "a listed text channel counts its readers"
        );
        assert_eq!(rooms[0].id, "discord:10:21");
        assert!(rooms.iter().all(|room| room.network == Network::Discord));
        assert!(rooms[0].capabilities.categories && rooms[0].capabilities.forward);
        assert_eq!(
            rooms[2].people[0].name, "Ann",
            "who is in voice shows without joining"
        );
        assert!(rooms[2].people[0].muted && rooms[3].people.is_empty());
        assert!(rooms[2].people[0].streaming, "who is live shows");
        assert_eq!(rooms[2].people[0].avatar.as_deref(), Some("ann.png"));
        assert!(rooms.iter().all(|room| room.category.is_empty()));
        assert!(!rooms[0].voice && !rooms[0].encrypted && !rooms[0].read_only);
        assert!(rooms[1].read_only && !rooms[1].locked);
        assert_eq!(rooms[2].id, "discord:10:11");
        assert!(rooms[2].voice && !rooms[2].locked);
        assert!(rooms[3].join_locked && !rooms[3].locked);
        assert_eq!(rooms.len(), 4, "hidden channels stay hidden");
        assert_eq!(servers[0].id, "discord:10");
        assert_eq!(servers[0].icon.as_deref(), Some("icon.png"));
        assert_eq!(
            servers[0].channels,
            [
                "discord:10:21",
                "discord:10:22",
                "discord:10:11",
                "discord:10:12"
            ]
        );
        let (rooms, _) = index(&snapshot, true);
        assert!(rooms.len() == 6 && rooms[2].locked && rooms[5].locked);
        assert_eq!(parse_room("discord:10:11"), Some(("10", "11")));
        assert_eq!(parse_room("!room:example.org"), None);
    }
}
