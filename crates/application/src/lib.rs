use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::Arc,
};

use selixyyap_model::chat::{
        self, ChatMember, ChatMessage, ChatRoom, ChatServer, Command, Contact, DiscordCommand,
        Event, ForwardFailure, MentionGroup, Picture, Profile, ProfileRole, Reaction, Reacts,
        Reply, Role,
    };

use selixyyap_protocol_discord::discord;

use selixyyap_model::mention::{self, Candidate, Target};

use selixyyap_model::network::Network;

use selixyyap_model::voice::{self, JoinSound, Phase};

mod account_logins;
mod account_style;
mod activity_panel;
mod archive_folder;
mod archives;
mod arrange;
mod aside;
mod bridges;
mod browse;
mod calls;
mod channel_settings;
#[cfg(feature = "discord")]
mod client_gradients;
#[cfg(feature = "discord")]
mod client_theme;
mod commands;
mod compose;
mod contacts;
mod cosmetics;
mod discord_account;
mod email_settings;
mod dm_line;
mod ephemeral;
mod forum;
mod gifs;
mod gift;
mod group_servers;
mod header;
mod inbox;
mod interactions;
mod join;
mod link_prompts;
mod members;
mod messages;
mod mfa;
mod mfa_debug;
mod event_submit;
mod new_event;
mod new_post;
mod oauth;
mod place_search;
mod person_prompt;
mod places;
mod polls;
mod prefetch;
mod preview;
mod preview_picture;
mod preview_scene;
mod privacy;
mod profile_editor;
mod profiles;
mod reactions;
mod voter_tips;
mod rooms;
mod saved_accounts;
mod scheduled_event;
mod server;
mod server_moves;
mod server_order;
mod server_create;
mod server_settings;
mod notice;
mod session;
mod sign_in;
mod slash;
mod stickers;
mod threads;
mod user_settings_page;

pub use archives::{ArchivedItem, ArchivedKind};
pub use arrange::{Landing, MoveSync};
pub use browse::{BrowseChannels, BrowsedChannel, BrowsedKind};
pub use channel_settings::{
    ChannelInput, ChannelSection, ChannelSettingsScreen, OverwriteConfirm, OverwriteRules,
    OverwriteState, Overwrites, channel_groups, channel_permission,
};
pub use commands::{AppCommands, CommandTarget, SlashCommand};
pub use contacts::ContactEdit;
pub use cosmetics::Cosmetics;
pub use forum::{ForumInfo, ForumPost, ForumPosts, ForumView};
pub use gifs::{AskedPicture, GifPicker, GifPicture, GifView};
pub use gift::{GiftDialog, GiftShop, GiftShopInput};
pub use group_servers::GroupPlace;
pub use interactions::{InteractionModal, Interactions, ModalField, SelectChoice, SelectMenu};
pub use join::JoinDialog;
pub use link_prompts::{EventPrompt, GiftPrompt, OAuthPrompt, permission_names};
pub use members::{BAN_HISTORY, RoleChoice, TIMEOUT_TIMES};
pub use person_prompt::{PersonPrompt, person_prompt};
#[cfg(all(feature = "discord", any(test, feature = "test-fixtures")))]
pub use members::{member_server, with_clubs};
pub use mfa::MfaPrompt;
pub use new_event::{EventField, NewEvent};
pub use new_post::{NewPost, POST_TAGS, POST_TITLE_LIMIT};
pub use oauth::OAuthDialog;
pub use place_search::Place;
pub use saved_accounts::MAX_ACCOUNTS;
pub use sign_in::{DiscordSignIn, SignInStep};
pub use user_settings_page::UserSettingsPage;
pub use server_create::{NewServer, ServerPurpose, ServerStep, TEMPLATES};
pub use places::{
    ChannelAsk, ChannelDialog, INVITE_AGES, INVITE_USES, InviteDialog, LeaveDialog, ListedCategory,
    SLOWMODES,
};
pub use polls::{
    ANSWER_LIMIT, DraftAnswer, POLL_ANSWERS, POLL_HOURS, PollDraft, PollEdit, QUESTION_LIMIT,
    VoteRefusal,
};
pub use profile_editor::{
    BIO_LIMIT, NAME_LIMIT, NotAColour, PRONOUNS_LIMIT, PictureEdit, ProfileEditor, ProfileText,
    parse_colour,
};
pub use reactions::{ReactionTip, ReactionsWindow, TIP_PEOPLE};
pub use voter_tips::voter_key;
pub use inbox::{Inbox, InboxTab, Mention};
pub use rooms::{MUTE_TIMES, MenuChoice, network_id, network_link};
pub use scheduled_event::EventDialog;
pub use server_moves::ServerMoves;
pub use server_order::ServerDrop;
pub use server_settings::{
    ADD_MEMBERS_LIMIT, AFK_TIMEOUTS, AUDIT_ACTIONS, AUDIT_PAGE, AddMembers, AuditInput, AuditKind,
    AuditLine, AuditLogPage, AuditRow, AuditSpan, AuditWords, BANS_BATCH, BANS_PER_PAGE, BOOSTED,
    BanInput, BansPage, BoostPage, DEFAULT_ROLE_COLOR, DESCRIPTION_LIMIT, DeleteAsk,
    EMOJI_NAME_LIMIT, EmojiInput, EmojiPage, EmojiUpload, EngagementPage, ExpressionRules,
    FILTER_ALL, HIGHEST_VERIFICATION, InviteInput, InvitesPage, LEVEL_BOOSTS, MEMBER_PAGE_SIZES,
    MEMBER_SORTS, MEMBERS_CHUNK, MemberInput, MembersPage, MfaRule, Ownership, OwnershipInput,
    PAUSE_HOURS, Page as SettingsPage, PermissionGroup, PermissionInfo, PermissionLock,
    ProfilePage, ROLE_COLORS, ROLE_NAME_LIMIT, ROLE_PERMISSIONS, RoleConfirm, RoleDraft, RoleInput,
    RoleLock, RoleRules, RoleTab, RolesPage, SETUP_TIPS, STICKER_DESCRIPTION_LIMIT,
    STICKER_NAME_LIMIT, SafetyChoice, SafetyPage, SecurityDraft, ServerSettings, SettingsChoice,
    SettingsText, SettingsToggle, TemplateInput, TemplatePage, StickerCard, StickerDraft, StickerInput, StickersPage,
    TransferAsk, WELCOME, WELCOME_STICKER, emoji_name,
};
pub use slash::{CommandDraft, CommandRow, OptionDraft};
pub use stickers::{FREQUENT_STICKERS, ServerStickers, StickerPicker, StickerPicture, StickerUse};
pub use threads::{
    NewThread, THREAD_NAME_LIMIT, ThreadFrom, ThreadList, ThreadSearch, ThreadSections,
    default_thread_name,
};

use calls::call_sounds;
use compose::has_markdown;
use preview::{preview_members, sample_actions};
use profiles::{dm_profile, keep_board, names_games, same_board};

const MENTION_SUGGESTIONS: usize = 8;
const MENTION_GROUPS: usize = 4;

const STOPPED: &str = "notice.connection_stopped";

pub const DEFAULT_REACTIONS: [&str; 4] = ["👍", "❤️", "😂", "🎉"];

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Navigation {
    #[default]
    DirectMessages,
    Server(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewDm {
    pub query: String,
    pub discord: Vec<Contact>,
    pub matrix: Vec<Contact>,
    pub chosen: Vec<Contact>,
    pub starting: bool,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscordLink {
    Starting,
    Checking,
    Code(String),
    Scanned(String),
    Captcha(String),
    Failed(String),
}

#[derive(Clone, Debug, Default)]
pub struct AddFriend {
    pub sending: bool,
    pub outcome: Option<Result<String, String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonDialog {
    pub user: String,
    pub name: String,
    pub ask: PersonAsk,
    pub location: &'static str,
    pub text: Option<String>,
    pub saving: bool,
    pub error: Option<String>,
    pub server: Option<String>,
    pub choice: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PersonAsk {
    Call,
    Note,
    Nickname,
    Unfriend,
    Block,
    Unblock,
    ServerNickname,
    Timeout,
    Kick,
    Ban,
}

#[derive(Clone, Debug, Default)]
pub struct StatusEditor {
    pub saving: bool,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearAfter {
    Never,
    Minutes(u32),
    Today,
}

impl ClearAfter {
    fn at(self, now: chrono::DateTime<chrono::Local>) -> Option<u64> {
        let at = match self {
            ClearAfter::Never => return None,
            ClearAfter::Minutes(minutes) => now + chrono::Duration::minutes(minutes.into()),
            ClearAfter::Today => now
                .date_naive()
                .succ_opt()?
                .and_hms_opt(0, 0, 0)?
                .and_local_timezone(chrono::Local)
                .earliest()?,
        };
        u64::try_from(at.timestamp_millis()).ok()
    }
}

impl NewDm {
    pub fn people(&self) -> impl Iterator<Item = &Contact> {
        self.discord.iter().chain(&self.matrix)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pins {
    pub room: String,
    pub messages: Option<Result<Vec<ChatMessage>, String>>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Search {
    pub place: String,
    pub query: String,
    pub total: u32,
    pub results: Vec<chat::SearchHit>,
    pub next: u32,
    pub loading: bool,
    pub error: Option<String>,
}

impl Search {
    pub fn more(&self) -> bool {
        self.next < self.total
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddPeople {
    pub room: String,
    pub query: String,
    pub chosen: Vec<String>,
    pub adding: bool,
    pub error: Option<String>,
}

pub const GROUP_LIMIT: usize = 10;

pub const FORWARD_LIMIT: usize = 5;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Forwarding {
    pub room: String,
    pub item: String,
    pub quote: String,
    pub chosen: Vec<String>,
    pub note: String,
    pub error: Option<String>,
    pub query: String,
    pub pinned: Vec<String>,
}

#[derive(Default)]
pub struct PlacesUsed {
    uses: HashMap<String, chat::PlaceUses>,
    pending: Vec<(String, u64)>,
    visited: Vec<String>,
    fresh: bool,
    asked: bool,
    changes: u64,
}

struct ForwardSent {
    forwarding: Forwarding,
    waiting: Vec<String>,
    failed: Vec<(String, String)>,
    notes_unsent: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Viewer {
    pub item: String,
    pub index: usize,
    pub pictures: HashMap<usize, Option<Result<Arc<Picture>, &'static str>>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileView {
    pub profile: Profile,
    pub server: bool,
    pub large: bool,
    pub loading: bool,
    pub kept: bool,
    pub note: Option<String>,
    pub board_open: bool,
    pub activity_open: bool,
    pub wishlist_open: bool,
    pub account: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileTab {
    Board,
    Activity,
    Wishlist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DmScreen {
    Contacts,
    Requests,
    Archives,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryPlace {
    Room(String),
    Dm(DmScreen),
    Browse(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleView {
    pub id: String,
    pub name: String,
    pub color: Option<u32>,
    pub members: Option<Vec<ChatMember>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Compose {
    Reply {
        item: String,
        author: String,
        body: String,
        ping: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editing {
    pub room: String,
    pub item: String,
    pub text: String,
    pub original: String,
}

#[derive(Default)]
pub struct AppState {
    pub interactions: Interactions,
    pub app_commands: AppCommands,
    pub interaction_modal: Option<InteractionModal>,
    slash: slash::Slash,
    pub interaction_failed: Option<(String, String)>,
    pub select_menu: Option<SelectMenu>,
    pub voice: voice::State,
    pub discord_online: bool,
    pub discord_connecting: bool,
    pub discord_user: Option<String>,
    pub discord_presence: Option<String>,
    pub discord_friends: Arc<[String]>,
    pub discord_blocked: Vec<chat::Blocked>,
    pub discord_ignored: Arc<[String]>,
    #[cfg(feature = "discord")]
    pub discord_names: Option<selixyyap_discord::service::SharedNames>,
    pub pinned: Vec<String>,
    pub archived: std::collections::BTreeSet<String>,
    pub archive_folder: Option<String>,
    pub group_places: HashMap<String, GroupPlace>,
    pub group_notify: HashMap<String, chat::NotifyLevel>,
    pub person_dialog: Option<PersonDialog>,
    pub invite: Option<InviteDialog>,
    pub join: Option<JoinDialog>,
    pub oauth: Option<OAuthDialog>,
    pub scheduled_event: Option<EventDialog>,
    pub gift: Option<GiftDialog>,
    pub gift_shop: Option<GiftShop>,
    pub redeeming_gifts: Vec<String>,
    pub channel_dialog: Option<ChannelDialog>,
    pub leave: Option<LeaveDialog>,
    pub move_sync: Option<MoveSync>,
    pub profile_editor: Option<ProfileEditor>,
    pub profile_editor_changes: u64,
    pub server_settings: Option<ServerSettings>,
    pub channel_settings: Option<ChannelSettingsScreen>,
    pub mfa: Vec<MfaPrompt>,
    pub friends: Vec<chat::Friend>,
    pub friend_requests: Vec<chat::FriendRequest>,
    pub custom_status: Option<chat::CustomStatus>,
    pub discord_show_game: bool,
    pub discord_display: selixyyap_discord::display_settings::Display,
    discord_display_sent: selixyyap_discord::display_settings::Display,
    pub stream_previews_disabled: bool,
    pub discord_developer_mode: Option<bool>,
    pub discord_playing: Option<chat::Playing>,
    pub discord_privacy: selixyyap_discord::privacy::Privacy,
    pub discord_activities: chat::Activities,
    pub soundboard_volume: f32,
    pub discord_afk_timeout: u64,
    #[cfg(feature = "discord")]
    pub client_theme_shown: Option<Option<selixyyap_discord::client_theme::ClientTheme>>,
    #[cfg(feature = "discord")]
    pub discord_standard_theme: Option<selixyyap_discord::client_theme::Standard>,
    #[cfg(feature = "discord")]
    pub discord_standard_pending: Option<selixyyap_discord::client_theme::Standard>,
    pub join_sounds: Vec<JoinSound>,
    pub sound_catalog: Option<Arc<[voice::SoundGroup]>>,
    pub discord_linked: bool,
    pub discord_link: Option<DiscordLink>,
    pub discord_sign_in: DiscordSignIn,
    pub discord_accounts: Vec<chat::SavedAccount>,
    pub discord_logins: HashMap<String, chat::AccountLogin>,
    pub discord_active: Option<String>,
    pub adding_account: bool,
    pub manage_accounts: bool,
    pub bridges: std::collections::BTreeMap<Network, selixyyap_model::bridges::BridgeStatus>,
    pub bridge_warning: Option<Network>,
    pub bridge_resync: std::collections::BTreeSet<Network>,
    pub social: selixyyap_model::social::Social,
    pub contacts: selixyyap_model::contacts::Book,
    pub media_trusted: std::collections::BTreeSet<String>,
    pub add_friend: Option<AddFriend>,
    pub dm_screen: Option<DmScreen>,
    pub browse: Option<BrowseChannels>,
    pub profile_panel: bool,
    pub panel_profile: Option<Arc<ProfileView>>,
    pub status_editor: Option<StatusEditor>,
    pub show_hidden_channels: bool,
    pub sync_discord_reads: bool,
    pub reply_ping: bool,
    pub strip_tracking: bool,
    pub hide_nameplates: bool,
    pub hide_blocked: bool,
    pub skip_call_prompt: bool,
    pub activity_feed: Arc<[selixyyap_model::chat::FeedEntry]>,
    pub activity_people: Option<(String, Arc<[selixyyap_model::chat::FeedPerson]>)>,
    pub activity_cards_hidden: bool,
    pub activity_about: bool,
    pub user_settings_page: Option<UserSettingsPage>,
    pub cosmetics: Cosmetics,
    pub switch_voice: Option<String>,
    pub pending_watch: Option<(String, String)>,
    pub pending_camera: Option<String>,
    pub nav_back: Vec<HistoryPlace>,
    pub nav_forward: Vec<HistoryPlace>,
    pub nav_walking: bool,
    pub account: Option<String>,
    pub account_name: Option<String>,
    pub account_username: Option<String>,
    pub account_email: Option<Arc<str>>,
    pub account_phone: Option<Arc<str>>,
    pub account_mfa: bool,
    pub account_devices: Option<usize>,
    pub account_standing: Option<u32>,
    pub account_emails: Vec<(String, bool)>,
    pub account_adult: bool,
    pub account_avatar: Option<String>,
    pub account_decoration: Option<Arc<str>>,
    pub profile_effects: Vec<Arc<selixyyap_model::chat::ProfileEffect>>,
    pub account_nameplate: Option<selixyyap_model::chat::Nameplate>,
    pub account_profile: Option<Arc<Profile>>,
    pub account_profile_asked: bool,
    pub account_status: Option<String>,
    pub preview: bool,
    pub busy: bool,
    pub trusted: bool,
    pub online: bool,
    pub storage: Option<&'static str>,
    pub notice: Option<String>,
    pub toast: Option<String>,
    pub rooms: Vec<Arc<ChatRoom>>,
    pub servers: Vec<Arc<ChatServer>>,
    pub server_previews: HashMap<String, chat::ServerPreview>,
    pub tag_server: Option<(String, chat::TagServerAnswer)>,
    pub typing: HashMap<String, Vec<String>>,
    pub voice_places: Arc<HashMap<String, (Arc<str>, bool)>>,
    pub mention_query: Option<(char, String)>,
    pub mention_groups: Vec<MentionGroup>,
    pub found_members: Vec<ChatMember>,
    pub pictures: HashMap<String, Arc<Picture>>,
    pub picture_changes: u64,
    pub category_changes: u64,
    pub list_changes: u64,
    pub people_changes: u64,
    pub navigation: Navigation,
    pub selected: Option<String>,
    pub voice_chat: bool,
    pub aside: Option<aside::Aside>,
    pub room_ready: bool,
    pub messages: Arc<Vec<Arc<ChatMessage>>>,
    pub members: Option<Result<Arc<Vec<ChatMember>>, &'static str>>,
    pub loading_history: bool,
    pub history_start: bool,
    pub history_unavailable: bool,
    pub history_failed: bool,
    pub detached: bool,
    pub loading_later: bool,
    pub later_failed: bool,
    pub jump: Option<(String, u64)>,
    pub first_unread: Option<String>,
    pub seen: Option<String>,
    pub unread_jump: u64,
    pub reading: bool,
    pub caught_up: bool,
    pub sending: Option<String>,
    pub confirm_delete: Option<String>,
    pub vote_refused: Option<VoteRefusal>,
    pub confirm_end_poll: Option<String>,
    pub poll_draft: Option<PollDraft>,
    pub forwarding: Option<Forwarding>,
    pub places_used: PlacesUsed,
    pub discord_emojis: DiscordEmojiLists,
    pub switcher: Option<String>,
    pub new_dm: Option<NewDm>,
    pub pins: Option<Pins>,
    pub search: Option<Search>,
    pub inbox: Option<Inbox>,
    pub threads: Option<ThreadList>,
    pub forum: Option<ForumView>,
    pub new_thread: Option<NewThread>,
    pub new_post: Option<NewPost>,
    pub new_event: Option<NewEvent>,
    pub server_privacy: Option<String>,
    pub hovered_reaction: Option<(String, String)>,
    pub reaction_tips: Vec<ReactionTip>,
    pub reactions: Option<ReactionsWindow>,
    pub gifs: GifPicker,
    pub favorite_gifs: Option<Vec<chat::FavoriteGif>>,
    pub favorite_gifs_changed: u32,
    pub stickers: StickerPicker,
    pub add_people: Option<AddPeople>,
    pub topic: Option<Arc<chat::Topic>>,
    pub viewer: Option<Viewer>,
    pub video: Option<chat::Video>,
    pub voice_message: Option<chat::VoicePlayback>,
    pub voice_tuning: chat::VoiceTuning,
    pub profile: Option<Arc<ProfileView>>,
    pub role: Option<RoleView>,
    pub selection_version: u64,
    pub reset_version: u64,
    drafts: HashMap<String, String>,
    compose: HashMap<String, Compose>,
    edit: Option<Editing>,
    staged: HashMap<String, Vec<chat::Staged>>,
}

impl AppState {
    pub fn edited_profile(&mut self) -> Option<&mut ProfileEditor> {
        let editor = self.profile_editor.as_mut()?;
        self.profile_editor_changes = self.profile_editor_changes.wrapping_add(1);
        Some(editor)
    }

    pub fn profile_editor_changed(&mut self) {
        self.profile_editor_changes = self.profile_editor_changes.wrapping_add(1);
    }

    pub fn people_changed(&mut self) {
        self.people_changes = self.people_changes.wrapping_add(1);
    }

    pub fn do_not_disturb(&self) -> bool {
        self.discord_presence.as_deref() == Some("dnd")
    }

    pub fn account_presence(&self) -> Option<chat::Presence> {
        if self.preview {
            return None;
        }
        if !self.discord_online {
            return Some(chat::Presence::Offline);
        }
        Some(match self.discord_presence.as_deref() {
            Some("idle") => chat::Presence::Idle,
            Some("dnd") => chat::Presence::DoNotDisturb,
            Some("invisible") => chat::Presence::Offline,
            _ => chat::Presence::Online,
        })
    }

    pub fn selected_room(&self) -> Option<&ChatRoom> {
        self.rooms
            .iter()
            .map(Arc::as_ref)
            .find(|room| Some(&room.id) == self.selected.as_ref())
    }

    #[cfg(feature = "discord")]
    pub fn opens_discord_route(&self, route: &discord::DiscordRoute) -> bool {
        use discord::DiscordRoute;
        let server = |guild: &str| {
            let id = discord::server_id(guild);
            self.servers.iter().any(|server| server.id == id)
        };
        match route {
            DiscordRoute::Invite { .. } => self.discord_online || self.preview,
            DiscordRoute::Authorize { .. } => self.discord_online || self.preview,
            DiscordRoute::Event { guild, .. } => {
                (self.discord_online || self.preview) && server(guild)
            }
            DiscordRoute::Gift { .. } => self.discord_online || self.preview,
            DiscordRoute::DirectMessages => self.discord_linked,
            DiscordRoute::Server { guild } => server(guild),
            DiscordRoute::Channel { guild, channel }
            | DiscordRoute::Message { guild, channel, .. } => {
                let room = discord::room_id(guild, channel);
                self.rooms.iter().any(|known| known.id == room)
                    || (self.discord_online
                        && !self.preview
                        && guild != discord::DM_GUILD
                        && server(guild))
            }
            DiscordRoute::User { user } => {
                self.discord_online
                    || self.friends.iter().any(|friend| &friend.id == user)
                    || (self.selected_room().is_some() && self.person(user).is_some())
            }
        }
    }

    pub fn draft(&self) -> &str {
        self.selected
            .as_ref()
            .and_then(|id| self.drafts.get(id))
            .map_or("", String::as_str)
    }

    pub fn draft_in(&self, room: &str) -> &str {
        self.drafts.get(room).map_or("", String::as_str)
    }

    pub fn staged(&self) -> &[chat::Staged] {
        self.selected
            .as_ref()
            .and_then(|id| self.staged.get(id))
            .map_or(&[], Vec::as_slice)
    }

    pub fn edit(&self) -> Option<&Editing> {
        self.edit.as_ref()
    }

    pub fn compose(&self) -> Option<&Compose> {
        self.selected.as_ref().and_then(|id| self.compose.get(id))
    }

    pub fn message(&self, item: &str) -> Option<&ChatMessage> {
        self.messages
            .iter()
            .chain(self.aside.iter().flat_map(|aside| aside.messages.iter()))
            .find(|message| message.item == item)
            .map(Arc::as_ref)
    }

    pub fn message_link(&self, item: &str) -> Option<(String, String)> {
        let room = self.room_of(item)?;
        let id = discord::item_order(item)?;
        if Network::of(room) != Network::Discord
            || self.message(item)?.delivery != chat::Delivery::Sent
        {
            return None;
        }
        Some((format!("{}/{id}", network_link(room)), id.to_string()))
    }

    pub fn can_write(&self) -> bool {
        !self.busy
            && self.room_ready
            && self.shows_text()
            && self.selected_room().is_some_and(|room| self.writable(room))
    }

    pub fn writable(&self, room: &ChatRoom) -> bool {
        if !room.has_text() {
            false
        } else if room.network == Network::Discord {
            (self.discord_online || self.preview) && !room.locked && !room.read_only
        } else {
            !room.locked && !room.read_only
        }
    }

    pub fn reactable(&self, room: &ChatRoom) -> Reacts {
        if !room.has_text() {
            Reacts::None
        } else if room.network == Network::Discord {
            if (self.discord_online || self.preview) && !room.locked {
                room.reacts
            } else {
                Reacts::None
            }
        } else if self.writable(room) {
            Reacts::Any
        } else {
            Reacts::None
        }
    }

    pub fn lists_members(&self) -> bool {
        self.selected_room()
            .is_some_and(|room| !room.voice && !room.forum && !(room.direct && room.members <= 2))
    }

    pub fn one_to_one(&self) -> Option<&ChatRoom> {
        self.selected_room().filter(|room| self.one_to_one_of(room))
    }

    pub fn one_to_one_of(&self, room: &ChatRoom) -> bool {
        room.direct && room.members <= 2 && (room.person.is_some() || room.network.is_bridged())
    }

    pub fn dialog_open(&self) -> bool {
        self.interaction_modal.is_some()
            || self.select_menu.is_some()
            || !self.mfa.is_empty()
            || self.forwarding.is_some()
            || self.new_dm.is_some()
            || self.add_friend.is_some()
            || self.status_editor.is_some()
            || self.person_dialog.is_some()
            || self.invite.is_some()
            || self.join.is_some()
            || self.oauth.is_some()
            || self.scheduled_event.is_some()
            || self.gift.is_some()
            || self.gift_shop.is_some()
            || self.channel_dialog.is_some()
            || self.leave.is_some()
            || self.move_sync.is_some()
            || self.profile_editor.is_some()
            || self.server_settings.is_some()
            || self.channel_settings.is_some()
            || self.poll_draft.is_some()
            || self.confirm_delete.is_some()
            || self.vote_refused.is_some()
            || self.confirm_end_poll.is_some()
            || self.reactions.is_some()
            || self.add_people.is_some()
            || self.switch_voice.is_some()
            || self.viewer.is_some()
    }

    const HISTORY: usize = 50;

    pub fn place(&self) -> Option<HistoryPlace> {
        if let Some(screen) = self.dm_screen {
            Some(HistoryPlace::Dm(screen))
        } else if let Some(browse) = &self.browse {
            Some(HistoryPlace::Browse(browse.server.clone()))
        } else {
            self.selected.clone().map(HistoryPlace::Room)
        }
    }

    pub fn place_exists(&self, place: &HistoryPlace) -> bool {
        match place {
            HistoryPlace::Room(id) => self.rooms.iter().any(|room| &room.id == id),
            HistoryPlace::Dm(_) => true,
            HistoryPlace::Browse(server) => self.offers_browse(server),
        }
    }

    pub(crate) fn record_visit(&mut self, previous: Option<HistoryPlace>, next: &HistoryPlace) {
        let Some(previous) = previous.filter(|previous| previous != next) else {
            return;
        };
        if self.nav_back.last() != Some(&previous) {
            self.nav_back.push(previous);
            if self.nav_back.len() > Self::HISTORY {
                self.nav_back.remove(0);
            }
        }
        self.nav_forward.clear();
    }

    pub fn can_go_back(&self) -> bool {
        self.can_go(&self.nav_back)
    }

    pub fn can_go_forward(&self) -> bool {
        self.can_go(&self.nav_forward)
    }

    fn can_go(&self, places: &[HistoryPlace]) -> bool {
        let current = self.place();
        places
            .iter()
            .any(|place| Some(place) != current.as_ref() && self.place_exists(place))
    }

    pub fn in_scope(&self, room: &ChatRoom) -> bool {
        match &self.navigation {
            Navigation::DirectMessages => room.direct,
            Navigation::Server(id) => {
                !room.direct
                    && self
                        .servers
                        .iter()
                        .any(|server| &server.id == id && server.channels.contains(&room.id))
            }
        }
    }

    fn hidden_muted(&self, room: &ChatRoom) -> bool {
        room.muted && room.mentions == 0 && self.selected.as_ref() != Some(&room.id)
    }

    pub fn scoped_rooms(&self) -> impl Iterator<Item = &ChatRoom> {
        self.rooms_in_scope(true)
    }

    pub fn rooms_in_scope(&self, hide_archived: bool) -> impl Iterator<Item = &ChatRoom> {
        let server = match &self.navigation {
            Navigation::DirectMessages => None,
            Navigation::Server(id) => self.servers.iter().find(|server| &server.id == id),
        };
        let channels: Option<HashSet<&str>> = match &self.navigation {
            Navigation::DirectMessages => None,
            Navigation::Server(_) => Some(
                server
                    .map(|server| server.channels.iter().map(String::as_str).collect())
                    .unwrap_or_default(),
            ),
        };
        let hide_muted = server.is_some_and(|server| server.hide_muted);
        let in_archived = server.is_some_and(|server| self.is_archived(&server.id));
        let shown: HashSet<&str> = self
            .rooms
            .iter()
            .filter(|room| {
                room.unlisted && (room.mentions > 0 || self.selected.as_ref() == Some(&room.id))
            })
            .map(|room| room.parent.as_deref().unwrap_or(&room.id))
            .collect();
        self.rooms
            .iter()
            .map(Arc::as_ref)
            .filter(move |room| !hide_archived || !self.archive_hides(room, in_archived))
            .filter(move |room| match &channels {
                None => room.direct,
                Some(channels) => {
                    !room.direct
                        && channels.contains(room.id.as_str())
                        && !(hide_muted && self.hidden_muted(room))
                        && !(room.unlisted
                            && !shown.contains(room.parent.as_deref().unwrap_or(&room.id)))
                }
            })
    }

    pub fn typing_line(&self) -> String {
        let names = self
            .selected
            .as_ref()
            .and_then(|room| self.typing.get(room))
            .map(Vec::as_slice)
            .unwrap_or_default();
        match names {
            [] => String::new(),
            [one] => selixyyap_i18n::i18n::fill(selixyyap_i18n::i18n::tr("typing.one"), &[one]),
            [one, two] => selixyyap_i18n::i18n::fill(selixyyap_i18n::i18n::tr("typing.two"), &[one, two]),
            [one, two, three] => selixyyap_i18n::i18n::fill(selixyyap_i18n::i18n::tr("typing.three"), &[one, two, three]),
            _ => {
                let people = selixyyap_i18n::i18n::tr("typing.several_people").to_string();
                selixyyap_i18n::i18n::fill(selixyyap_i18n::i18n::tr("typing.several"), &[&people])
            }
        }
    }

    pub fn typing_marks(&self) -> Vec<String> {
        let names = self
            .selected
            .as_ref()
            .and_then(|room| self.typing.get(room))
            .map(Vec::as_slice)
            .unwrap_or_default();
        match names.len() {
            0..=3 => names.to_vec(),
            _ => vec![selixyyap_i18n::i18n::tr("typing.several_people").to_string()],
        }
    }

    pub fn person(&self, user: &str) -> Option<ChatMember> {
        let known = self
            .members
            .iter()
            .flatten()
            .flat_map(|members| members.iter())
            .chain(&self.found_members)
            .chain(
                self.role
                    .iter()
                    .flat_map(|role| role.members.iter().flatten()),
            )
            .find(|member| member.id == user);
        if let Some(member) = known {
            return Some(member.clone());
        }
        let sender = |message: &&Arc<ChatMessage>| {
            message.sender == user || discord::sender_user(&message.sender) == Some(user)
        };
        if let Some(message) = self.messages.iter().rev().find(sender) {
            return Some(ChatMember {
                bot: false,
                verified_app: false,
                id: user.to_owned(),
                name: message.author.clone(),
                username: None,
                role: Role::Member,
                avatar: message.avatar.clone(),
                decoration: None,
                nameplate: None,
                style: None,
                group: None,
                presence: None,
                color: message.color,
                activity: None,
                activities: Default::default(),
                roles: Default::default(),
                timed_out_until: None,
                tag: None,
                group_icon: None,
                role_icon: None,
                boosting_since: None,
            });
        }
        if let Some(person) = self
            .selected_room()
            .into_iter()
            .chain(self.rooms.iter().map(Arc::as_ref))
            .flat_map(|room| &room.people)
            .find(|person| person.id == user)
        {
            return Some(ChatMember {
                bot: false,
                verified_app: false,
                id: user.to_owned(),
                name: person.name.clone(),
                username: None,
                role: Role::Member,
                avatar: person.avatar.clone(),
                decoration: None,
                nameplate: None,
                style: None,
                group: None,
                presence: None,
                color: None,
                activity: None,
                activities: Default::default(),
                roles: Default::default(),
                timed_out_until: None,
                tag: None,
                group_icon: None,
                role_icon: None,
                boosting_since: None,
            });
        }
        let target = Target::User(user.to_owned());
        let mentioned = self
            .messages
            .iter()
            .flat_map(|message| &message.mentions)
            .find(|mention| mention.target == target)
            .map(|mention| mention.text.trim_start_matches('@').to_owned());
        let name = mentioned?;
        Some(ChatMember {
            bot: false,
            verified_app: false,
            id: user.to_owned(),
            name,
            username: None,
            role: Role::Member,
            avatar: None,
            decoration: None,
            nameplate: None,
            style: None,
            group: None,
            presence: None,
            color: None,
            activity: None,
            activities: Default::default(),
            roles: Default::default(),
            timed_out_until: None,
            tag: None,
            group_icon: None,
            role_icon: None,
            boosting_since: None,
        })
    }

    pub fn mention_candidates(&self) -> Vec<Candidate> {
        let Some(room) = self.selected.as_deref() else {
            return vec![];
        };
        let on_discord = Network::of(room) == Network::Discord;
        let mut seen: HashSet<String> = [&self.discord_user, &self.account]
            .into_iter()
            .flatten()
            .cloned()
            .collect();
        let mut candidates = Vec::new();
        let listed = self
            .members
            .iter()
            .flatten()
            .flat_map(|members| members.iter());
        let people = listed.chain(&self.found_members).map(|member| {
            (
                member.id.as_str(),
                &member.name,
                member.username.as_ref(),
                &member.avatar,
                member.color,
            )
        });
        let authors = self.messages.iter().map(|message| {
            (
                message.sender.as_str(),
                &message.author,
                None,
                &message.avatar,
                message.color,
            )
        });
        for (id, name, username, avatar, color) in people.chain(authors) {
            let id = discord::sender_user(id).unwrap_or(id);
            if id.is_empty() || name.is_empty() || !seen.insert(id.to_owned()) {
                continue;
            }
            candidates.push(Candidate {
                name: name.clone(),
                username: if on_discord {
                    username.cloned()
                } else {
                    Some(id.to_owned())
                },
                mention: if on_discord {
                    format!("<@{id}>")
                } else {
                    format!("<@{id}|{}>", name.replace(['|', '>'], ""))
                },
                avatar: avatar.clone(),
                color,
                group: false,
                channel: false,
                voice: false,
            });
        }
        candidates.extend(self.mention_groups.iter().map(|group| Candidate {
            name: group.name.clone(),
            username: None,
            mention: group.mention.clone(),
            avatar: None,
            color: group.color,
            group: true,
            channel: group.channel,
            voice: group.voice,
        }));
        candidates
    }

    pub fn mention_suggestions(&self) -> Vec<Candidate> {
        let Some((sigil, query)) = &self.mention_query else {
            return vec![];
        };
        let (groups, people): (Vec<Candidate>, Vec<Candidate>) = self
            .mention_candidates()
            .into_iter()
            .filter(|candidate| candidate.sigil() == *sigil)
            .partition(|candidate| candidate.group);
        if *sigil == '#' {
            return mention::matching(&groups, query, MENTION_SUGGESTIONS)
                .into_iter()
                .cloned()
                .collect();
        }
        let people = mention::matching(&people, query, MENTION_SUGGESTIONS);
        let groups = mention::matching(&groups, query, MENTION_GROUPS);
        people.into_iter().chain(groups).cloned().collect()
    }

    pub fn can_send(&self) -> bool {
        self.can_write()
            && self.sending.is_none()
            && (!self.draft().trim().is_empty() || !self.staged().is_empty())
    }

    pub fn can_attach(&self) -> bool {
        self.can_write() && !self.preview && self.staged().len() < chat::MAX_FILES
    }

    pub fn drop_refusal(&self, paths: &[PathBuf]) -> Option<chat::Refusal> {
        let limit = self.selected_room().map_or(0, |room| room.upload_limit);
        chat::Refusal::of(paths, self.staged().len(), limit)
    }

    pub fn upload_destination(&self) -> String {
        self.selected_room()
            .map(|room| self.destination(room))
            .unwrap_or_default()
    }

    pub fn destination(&self, room: &ChatRoom) -> String {
        if room.parent.is_some() {
            format!("\"{}\"", room.name)
        } else if room.direct && room.members <= 2 && room.person.is_some() {
            format!("@{}", room.name)
        } else if room.direct || room.voice {
            room.name.clone()
        } else {
            format!("#{}", room.name)
        }
    }

    pub fn can_mark_spoilers(&self) -> bool {
        self.selected_room()
            .is_some_and(|room| room.capabilities.spoilers)
    }

    pub fn can_forward_to(&self, from: &str, room: &ChatRoom) -> bool {
        !self.busy
            && room.network == Network::of(from)
            && room.capabilities.forward
            && !room.forum
            && self.writable(room)
    }

    pub fn relation(&self, user: &str) -> Relation {
        if self.discord_user.as_deref() == Some(user) {
            Relation::Me
        } else if self.discord_friends.iter().any(|friend| friend == user) {
            Relation::Friend
        } else {
            match self
                .friend_requests
                .iter()
                .find(|request| request.id == user)
            {
                Some(request) if request.incoming => Relation::Incoming,
                Some(_) => Relation::Outgoing,
                None if self.is_discord_bot(user) => Relation::Bot,
                None => Relation::Stranger,
            }
        }
    }

    fn is_discord_bot(&self, user: &str) -> bool {
        #[cfg(feature = "discord")]
        return self
            .discord_names
            .as_ref()
            .is_some_and(|names| names.read().is_bot(user));
        #[cfg(not(feature = "discord"))]
        {
            let _ = user;
            false
        }
    }

    pub fn is_blocked(&self, user: &str) -> bool {
        self.discord_blocked
            .iter()
            .any(|blocked| blocked.id == user)
    }

    pub fn dm_that(
        &self,
        can: impl Fn(&selixyyap_model::network::Capabilities) -> bool,
    ) -> Option<&ChatRoom> {
        self.selected_room()
            .filter(|room| room.direct && !room.request && can(&room.capabilities))
    }

    pub fn search_place(&self) -> Option<String> {
        let room = self.conversation_that(|can| can.search)?;
        Some(match discord::parse_room(&room.id) {
            Some((guild, _)) if !room.direct => discord::server_id(guild),
            _ => room.id.clone(),
        })
    }

    pub fn search_shown(&self) -> Option<&Search> {
        let room = self.conversation_that(|can| can.search)?;
        let search = self.search.as_ref()?;
        let here = match discord::parse_room(&room.id) {
            Some((guild, _)) if !room.direct => discord::parse_server(&search.place) == Some(guild),
            _ => search.place == room.id,
        };
        here.then_some(search)
    }

    pub fn conversation_that(
        &self,
        can: impl Fn(&selixyyap_model::network::Capabilities) -> bool,
    ) -> Option<&ChatRoom> {
        self.selected_room().filter(|room| {
            self.shows_text() && !room.locked && !room.request && can(&room.capabilities)
        })
    }

    pub fn shows_text(&self) -> bool {
        self.selected_room()
            .is_some_and(|room| !room.voice || self.voice_chat)
    }

    fn dm_people(&self) -> HashSet<&str> {
        let room = self.selected_room();
        room.and_then(|room| room.person.as_deref())
            .into_iter()
            .chain(
                self.members
                    .iter()
                    .flatten()
                    .flat_map(|members| members.iter())
                    .map(|member| member.id.as_str()),
            )
            .collect()
    }

    pub fn group_room(&self) -> usize {
        let members = self.selected_room().map_or(0, |room| room.members.max(2));
        GROUP_LIMIT.saturating_sub(members as usize)
    }

    pub fn addable_friends(&self) -> Vec<&chat::Friend> {
        let Some(picker) = &self.add_people else {
            return vec![];
        };
        let query = picker.query.trim().to_lowercase();
        let present = self.dm_people();
        self.friends
            .iter()
            .filter(|friend| !present.contains(friend.id.as_str()))
            .filter(|friend| {
                let name = friend.name.to_lowercase();
                name.starts_with(&query)
                    || name.split_whitespace().any(|word| word.starts_with(&query))
            })
            .collect()
    }

    pub fn can_join_voice(&self, id: &str) -> bool {
        !matches!(self.voice.phase, Phase::Joining | Phase::Leaving)
            && self.rooms.iter().any(|room| {
                room.id == id
                    && (room.voice
                        || (room.direct && room.capabilities.dm_calls && !room.request))
                    && !room.locked
                    && !room.join_locked
                    && if room.network == Network::Discord {
                        (self.discord_online || self.preview) && !self.busy
                    } else {
                        self.preview
                            || (self.trusted && self.online && room.encrypted && !self.busy)
                    }
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Me,
    Friend,
    Incoming,
    Outgoing,
    Bot,
    Stranger,
}

pub enum Action {
    UseButton {
        item: String,
        custom_id: String,
    },
    OpenSelect {
        item: String,
        custom_id: String,
    },
    OpenModalSelect(usize),
    ToggleSelect(usize),
    SearchSelect(String),
    SubmitSelect,
    CloseSelect,
    SetModalField {
        index: usize,
        value: String,
    },
    AddModalFiles {
        index: usize,
        files: Vec<PathBuf>,
    },
    RemoveModalFile {
        index: usize,
        file: usize,
    },
    SubmitModal,
    CloseModal,
    SlashQuery(String),
    PickCommand(usize),
    SetCommandOption {
        index: usize,
        value: String,
    },
    RunAppCommand {
        command: String,
        target: Option<String>,
    },
    AskAppCommands,
    FocusCommandOption(usize),
    CloseCommand(bool),
    DismissEphemeral(String),
    Navigate(Navigation),
    SelectRoom(String),
    MarkRead(String),
    Open(String),
    PrefetchHistory(String),
    PrefetchServer(String),
    OpenChat(String),
    ShowVoiceChat(bool),
    GoToCall,
    OpenAside(String),
    CloseAside,
    ExpandAside,
    AsideEarlier,
    SetAsideDraft(String),
    SendAside,
    CancelAsideCompose,
    StageAside(Vec<PathBuf>),
    UnstageAside(usize),
    ToggleAsideSpoiler(usize),
    SetDraft(String),
    MentionQuery(Option<(char, String)>),
    OpenNewDm,
    EditLast,
    NewDmQuery(String),
    StartDm(Contact),
    ToggleNewDm(String),
    StartNewDm,
    CloseNewDm,
    Send,
    Reply(String),
    Edit(String),
    SetEditText(String),
    SaveEdit,
    CancelEdit,
    CancelCompose,
    React {
        item: String,
        key: String,
    },
    RequestDelete(String),
    DeleteNow(String),
    Vote {
        item: String,
        answers: Vec<u64>,
    },
    OpenPollDraft,
    EditPoll(PollEdit),
    PostPoll,
    ClosePollDraft,
    AskEndPoll(String),
    CancelEndPoll,
    EndPoll,
    ShowVoters {
        item: String,
        answer: Option<u64>,
    },
    PinMessage(String),
    MarkUnread(String),
    StartForward(String),
    ChooseForward(String),
    SearchForward(String),
    Forward(String),
    CloseForward,
    ToggleSwitcher,
    SearchSwitcher(String),
    SwitchTo(String),
    CloseSwitcher,
    ConfirmDelete,
    CancelDelete,
    DismissVoteRefusal,
    Retry(String),
    CancelSend(String),
    Stage(Vec<PathBuf>),
    Unstage(usize),
    ToggleSpoiler(usize),
    SaveAttachment {
        item: String,
        index: usize,
        path: PathBuf,
    },
    BridgeFetch {
        item: String,
        index: usize,
    },
    TrustMedia {
        room: String,
        trusted: bool,
    },
    ProtectMedia(bool),
    CopyAttachment {
        item: String,
        index: usize,
    },
    ViewImage {
        item: String,
        index: usize,
    },
    PlayVideo {
        item: String,
        index: usize,
        width: u32,
        height: u32,
    },
    Video(chat::VideoCommand),
    ToggleVoiceMessage(String),
    CycleVoiceMessageSpeed,
    VoiceMessageVolume(f32),
    MuteVoiceMessages(bool),
    MoveVoiceMessage(String, f32),
    StepImage(isize),
    CloseImage,
    DismissNotice,
    DismissToast,
    Earlier,
    VisibleMessages {
        room: String,
        items: Vec<String>,
        at_end: bool,
    },
    Jump(String),
    JumpInRoom {
        room: String,
        item: String,
    },
    JumpToUnread,
    Reading(bool),
    Later,
    JumpToPresent,
    LoadPictures(Vec<String>),
    LoadPicturesFirst(Vec<String>),
    UnloadEmojiPictures,
    KeepEmojiPictures(Vec<String>),
    CacheEmojiPictures,
    Restore,
    Reconnect,
    Logout,
    Preview,
    RequestJoinVoice(String),
    StartVideoCall(String),
    NavigateBack,
    NavigateForward,
    AcceptCall(String),
    DeclineCall(String),
    Befriend(String),
    OpenDmScreen(DmScreen),
    Contacts(ContactEdit),
    Social(selixyyap_model::social::Ask),
    BrowseChannels,
    BrowseFollow {
        room: String,
        follow: bool,
    },
    MessagePerson(String),
    MessageFromProfile {
        user: String,
        text: String,
    },
    ShowProfilePanel(bool),
    RemoveFriendRequest(String),
    Pin {
        room: String,
        pinned: bool,
    },
    SetPinned(Vec<String>),
    Archive {
        id: String,
        archived: bool,
    },
    SetArchived(Vec<String>),
    SetArchiveFolder(Option<String>),
    OpenArchives,
    SetGroupLayout {
        places: HashMap<String, GroupPlace>,
        notify: HashMap<String, chat::NotifyLevel>,
    },
    MovePinned {
        room: String,
        onto: String,
    },
    CloseDm(String),
    ShowPins(bool),
    HoverReaction(Option<(String, String)>),
    OpenGifs,
    CloseGifs,
    SearchGifs(String),
    ShowGifs(GifView),
    SearchGifCategory(String),
    GifsShown {
        shown: Vec<(String, u32, u32)>,
        near_end: bool,
    },
    PickGif {
        url: String,
        insert: bool,
    },
    FavoriteGif(String),
    FavoriteMessageGif {
        item: String,
        index: usize,
    },
    LoadFavoriteGifs,
    OpenStickers,
    CloseStickers,
    StickersShown(Vec<String>),
    SearchStickers(String),
    PickSticker(String),
    FavoriteEmoji(String),
    WantedPictures(Vec<String>),
    FavoriteSticker(String),
    ShowReactions {
        item: String,
        key: Option<String>,
    },
    CloseReactions,
    ShowReactors(String),
    MoreReactors,
    RemoveReactor(String),
    ShowThreads(bool),
    SearchThreads(String),
    MoreThreads,
    SearchPosts(String),
    SortPosts(Option<bool>),
    MorePosts,
    NewPost,
    WriteNewPost {
        title: Option<String>,
        body: Option<String>,
    },
    TogglePostTag(String),
    CreatePost,
    OpenNewEvent(String),
    WriteNewEvent {
        field: EventField,
        text: String,
    },
    CreateNewEvent,
    CloseNewEvent,
    OpenServerPrivacy(String),
    CloseServerPrivacy,
    ReportMessage,
    CloseNewPost,
    LeaveNewPost,
    StayInNewPost,
    NewThread {
        message: Option<String>,
        from: ThreadFrom,
    },
    WriteNewThread {
        name: Option<String>,
        body: Option<String>,
    },
    SetThreadPrivate(bool),
    CreateThread,
    CloseNewThread,
    LeaveNewThread,
    StayInNewThread,
    Search(String),
    OpenInbox,
    InboxTab(InboxTab),
    CloseInbox,
    OpenFromInbox {
        room: String,
        item: Option<String>,
    },
    MarkInboxRead,
    DeleteMention(String),
    MoreResults,
    OpenAddPeople,
    AddPeopleQuery(String),
    ChoosePerson(String),
    AddPeople,
    CloseAddPeople,
    MuteDm {
        room: String,
        muting: chat::Muting,
    },
    ChangeNotifications {
        place: String,
        change: chat::NotificationChange,
    },
    PinChannel {
        room: String,
        pinned: bool,
    },
    MoveChannel {
        room: String,
        landing: Landing,
    },
    MoveServer {
        server: String,
        drop: ServerDrop,
    },
    AnswerMoveSync(Option<bool>),
    FollowChannel {
        room: String,
        follow: bool,
    },
    ShowAllChannels {
        server: String,
        show: bool,
    },
    JoinThread {
        room: String,
        join: bool,
        location: &'static str,
    },
    OpenInvite(String),
    MakeInvite {
        max_age: u32,
        max_uses: u32,
    },
    CloseInvite,
    InviteToServer {
        user: String,
        server: String,
    },
    OpenJoinServer,
    FindInvite(String),
    OpenInviteLink(String),
    JoinServer,
    OpenJoinCaptcha,
    OpenJoinForm,
    OpenCreateServer,
    CloseCreateServer,
    ChooseServerTemplate(Option<String>),
    ChooseServerPurpose(ServerPurpose),
    BackServerStep,
    PickServerIcon(Vec<PathBuf>),
    CreateServer(String),
    CloseJoin,
    OpenOAuthLink(String),
    ChooseOAuthGuild(String),
    AuthorizeOAuth,
    CloseOAuth,
    OpenEventLink {
        guild: String,
        event: String,
    },
    ToggleEventInterest,
    CloseEvent,
    OpenGiftLink(String),
    RedeemGift,
    OpenGiftInBrowser,
    CloseGift,
    GiftShop(GiftShopInput),
    NewChannel {
        place: String,
        kind: chat::ChannelKind,
    },
    AskChannel(ChannelAsk),
    OpenChannelSettings(String),
    ChannelSettings(ChannelInput),
    SaveChannel {
        kind: chat::ChannelKind,
        settings: chat::ChannelSettings,
        private: bool,
    },
    CloseChannelDialog,
    AskLeaveServer(String),
    AskLeaveGroup(String),
    ToggleSilentLeave,
    Leave,
    CloseLeave,
    EditProfile,
    EditServerProfile(String),
    WriteProfile {
        field: ProfileText,
        text: String,
    },
    PickProfilePicture {
        kind: chat::ProfilePicture,
        path: PathBuf,
    },
    ResetProfilePicture(chat::ProfilePicture),
    UndoProfileEdits,
    SaveProfile,
    UnlockNitro,
    CloseProfileEditor,
    OpenServerSettings(String),
    ServerSettingsSection(chat::SettingsSection),
    WriteServerSetting {
        field: SettingsText,
        text: String,
    },
    ToggleServerSetting(SettingsToggle),
    ChooseServerSetting(SettingsChoice),
    PickServerPicture {
        kind: chat::ServerPicture,
        path: PathBuf,
    },
    RemoveServerPicture(chat::ServerPicture),
    UndoServerSettings,
    SaveServerSettings,
    CloseServerSettings,
    Roles(RoleInput),
    Emoji(EmojiInput),
    Stickers(StickerInput),
    Members(MemberInput),
    Ownership(OwnershipInput),
    ReadBoostOffer,
    ServerTemplate(TemplateInput),
    DropEmojis(Vec<std::path::PathBuf>),
    Invites(InviteInput),
    Bans(BanInput),
    AuditLog(AuditInput),
    ChooseMfa(Option<chat::MfaMethod>),
    WriteMfa(String),
    ResendMfa,
    ConfirmMfa,
    CancelMfa,
    ChangeRelationship {
        user: String,
        change: chat::RelationshipChange,
        location: &'static str,
    },
    AskPerson {
        user: String,
        ask: PersonAsk,
        location: &'static str,
    },
    AnswerPerson(String),
    SaveNote {
        user: String,
        note: String,
    },
    ClosePersonDialog,
    MentionPerson(String),
    CallPerson(String),
    AskMember {
        place: String,
        user: String,
        ask: PersonAsk,
    },
    ChoosePersonOption(usize),
    ChangeMember {
        place: String,
        user: String,
        change: chat::MemberChange,
    },
    OpenAddFriend,
    AddFriend(String),
    CloseAddFriend,
    LinkDiscord,
    LinkDiscordToken(String),
    OpenDiscordCaptcha,
    CancelDiscordLink,
    UnlinkDiscord,
    SignInDiscord {
        login: String,
        password: String,
        undelete: bool,
    },
    ConfirmDiscordMfa(String),
    ChooseMfaMethod(selixyyap_model::discord_link::MfaMethod),
    SignInBack,
    AddDiscordAccount(bool),
    SwitchDiscordAccount(String),
    ForgetDiscordAccount(String),
    CheckDiscordAccounts,
    ManageDiscordAccounts(bool),
    BridgeWarn(Network),
    BridgeLink(Network),
    BridgeAnswer {
        network: Network,
        answer: String,
    },
    BridgeCancel(Network),
    BridgeUnlink(Network),
    BridgeResync(Network),
    BridgePlugins(selixyyap_model::bridges::Programs),
    OpenStatusEditor,
    SetCustomStatus {
        emoji: Option<String>,
        text: String,
        clear_after: ClearAfter,
    },
    ClearCustomStatus,
    CloseStatusEditor,
    SetStatus(String),
    SetStatusFor(String, u64),
    ShowGame(bool),
    Display(selixyyap_discord::display_settings::Edit),
    StreamPreviews(bool),
    DeveloperMode(bool),
    CountDevices,
    ReadStanding,
    ReadEmails,
    SetEmails(Vec<(String, bool)>),
    ChangePrivacy(selixyyap_discord::privacy::Change),
    SoundboardVolume(f32),
    AfkTimeout(u64),
    #[cfg(feature = "discord")]
    SetClientTheme {
        standard: selixyyap_discord::client_theme::Standard,
        client: Option<selixyyap_discord::client_theme::ClientTheme>,
    },
    #[cfg(feature = "discord")]
    ShowClientTheme(Option<Option<selixyyap_discord::client_theme::ClientTheme>>),
    LoadSoundCatalog,
    SetJoinSound {
        server: Option<String>,
        sound: Option<String>,
    },
    Inactive {
        since: Option<u64>,
        show_idle: bool,
    },
    ConfirmVoiceSwitch,
    CancelVoiceSwitch,
    ShowVoicePerson {
        room: String,
        user: String,
    },
    DismissVoiceError,
    Voice(voice::Command),
    UnmuteOnJoin,
    DeafenOnJoin,
    ShowHiddenChannels(bool),
    ReplyPing(bool),
    ToggleReplyPing {
        aside: bool,
    },
    StripTracking(bool),
    HideNameplates(bool),
    HideBlocked(bool),
    SkipCallPrompt(bool),
    WindowFocused(bool),
    ActivityCardsHidden(bool),
    ActivityAbout(bool),
    ShowUserSettingsPage(Option<UserSettingsPage>),
    OpenProfileTab(ProfileTab),
    LoadOwnProfile,
    ChooseServerTag(String),
    ChooseNameStyle {
        font: u8,
        effect: u8,
        colours: String,
    },
    OpenWishlist,
    SetCosmetics(Cosmetics),
    SyncDiscordReads(bool),
    AnswerRequest(bool),
    ShowProfile {
        user: String,
        large: bool,
    },
    PreviewServer(String),
    OpenServerTag(String),
    ShowDmProfile(String),
    OpenAccountCard,
    ShowFriendProfile {
        user: String,
        large: bool,
    },
    EnlargeProfile,
    CloseProfile,
    ShowRole(String),
    CloseRole,
}

pub enum Effect {
    Start(chat::Start),
    Backend(Command),
    Notify(chat::Alert),
    Sound(selixyyap_model::sound::Sound),
    ListDevices,
    LinkDiscord,
    LinkDiscordToken(String),
    StopDiscordLink,
    SavedAccounts(chat::SavedAccountsCommand),
    SignInDiscord(selixyyap_model::discord_link::SignIn),
    OpenPage(String),
    CopyPicture(Vec<u8>),
    PreviewCamera(Option<(Option<String>, selixyyap_media::picture::Feed)>),
}

type TimelineArc = Arc<Vec<Arc<ChatMessage>>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscordEmojiLists {
    pub favorites: Vec<String>,
    pub frequent: Vec<String>,
    pub reactions: Vec<String>,
}

#[derive(Default)]
pub struct Application {
    pub state: AppState,
    archive_sent: bool,
    feed_asks: activity_panel::FeedAsks,
    matrix_rooms: Vec<Arc<ChatRoom>>,
    matrix_servers: Vec<Arc<ChatServer>>,
    bridge_rooms: Vec<Arc<ChatRoom>>,
    bridge_servers: Vec<Arc<ChatServer>>,
    #[cfg(feature = "discord")]
    discord: Option<Arc<selixyyap_discord::service::Snapshot>>,
    #[cfg(feature = "discord")]
    discord_index: discord::Index,
    last_selected: HashMap<Navigation, String>,
    account_card_closed: Option<std::time::Instant>,
    samples: HashMap<String, Vec<Arc<ChatMessage>>>,
    reaction_uses: HashMap<String, u32>,
    requested_pictures: HashSet<String>,
    let_go_emoji: HashSet<String>,
    effect_pictures: Vec<String>,
    forwards: Vec<ForwardSent>,
    with_blocked: Option<(TimelineArc, TimelineArc)>,
    pictured_timeline: Arc<Vec<Arc<ChatMessage>>>,
    visible_messages: Vec<String>,
    pictures_kept: usize,
    emoji_pictures: usize,
    #[cfg(feature = "discord")]
    emoji_prefetched: HashSet<String>,
    #[cfg(feature = "discord")]
    emoji_cache_current: bool,
    #[cfg(feature = "discord")]
    server_icons_prefetched: HashSet<String>,
    searched: HashSet<String>,
    pending_open: Option<String>,
    pending_aside: Option<String>,
    first_message: Option<String>,
    aside_visible: Vec<String>,
    pictured_aside: Arc<Vec<Arc<ChatMessage>>>,
    pictured_rooms: Option<(u64, Navigation, Option<String>)>,
    starting_dm: bool,
    pending_call: bool,
    pending_message: Option<PendingMessage>,
    sent_draft: Option<String>,
    sent_files: Vec<PathBuf>,
    seeking: Option<Seeking>,
    focusing: bool,
    read_marker: Option<(String, bool)>,
    divider_waits: bool,
    held_unread: Option<String>,
    placing_seen: bool,
    shown: Vec<Shown>,
}

struct PendingMessage {
    user: String,
    text: String,
    shown: bool,
}

struct Seeking {
    item: String,
    unread: bool,
}

struct Shown {
    room: String,
    messages: Arc<Vec<Arc<ChatMessage>>>,
    members: Option<Result<Arc<Vec<ChatMember>>, &'static str>>,
}

const SHOWN: usize = discord::KEPT_CHANNELS;
const LISTED_PICTURES: usize = 150;
const KEPT_PICTURES: usize = 400;
const PICTURED_AROUND: usize = 30;

fn visible_range(
    timeline: &[Arc<ChatMessage>],
    visible: &[String],
) -> Option<std::ops::RangeInclusive<usize>> {
    let (first, last) = visible.first().zip(visible.last())?;
    let first = timeline.iter().position(|message| &message.item == first)?;
    let last = timeline.iter().position(|message| &message.item == last)?;
    (first <= last).then_some(first..=last)
}

fn pictures_on_screen<'a>(
    state: &'a AppState,
    timeline: &'a [Arc<ChatMessage>],
    list_avatars: bool,
    rooms: bool,
) -> impl Iterator<Item = &'a str> {
    let cosmetics = state.cosmetics;
    state
        .servers
        .iter()
        .filter(move |_| list_avatars)
        .filter_map(|server| server.icon.as_deref())
        .chain(state.account_avatar.as_deref())
        .chain(cosmetics.decoration(state.account_decoration.as_deref()))
        .chain(
            state
                .account_profile
                .iter()
                .filter_map(|profile| profile.banner.as_deref()),
        )
        .chain(
            state
                .account_profile
                .iter()
                .filter_map(move |profile| cosmetics.decoration(profile.decoration.as_deref())),
        )
        .chain(
            state
                .account_profile
                .iter()
                .filter_map(move |profile| cosmetics.effect(profile.effect.as_deref()))
                .filter_map(|sku| {
                    state
                        .profile_effects
                        .iter()
                        .find(|effect| effect.sku == sku)
                })
                .flat_map(|effect| {
                    effect
                        .still
                        .as_deref()
                        .into_iter()
                        .chain(effect.layers.iter().map(|layer| layer.src.as_str()))
                }),
        )
        .chain(
            state
                .account_nameplate
                .as_ref()
                .filter(|_| !state.hide_nameplates)
                .map(|plate| &*plate.picture),
        )
        .chain(
            list_avatars
                .then(|| state.scoped_rooms())
                .into_iter()
                .flatten()
                .flat_map(move |room| {
                    [
                        room.avatar.as_deref(),
                        cosmetics.decoration(room.decoration.as_deref()),
                        tag_badge(cosmetics, &room.tag),
                    ]
                })
                .flatten()
                .take(LISTED_PICTURES),
        )
        .chain(
            state
                .selected_room()
                .and_then(|room| room.avatar.as_deref()),
        )
        .chain(
            state
                .selected_room()
                .filter(|_| !state.hide_nameplates)
                .and_then(|room| room.nameplate.as_ref())
                .map(|plate| &*plate.picture),
        )
        .chain(
            state
                .friend_requests
                .iter()
                .filter(move |_| list_avatars)
                .filter(|_| state.navigation == Navigation::DirectMessages)
                .filter_map(|request| request.avatar.as_deref()),
        )
        .chain(
            state
                .friends
                .iter()
                .filter(move |_| list_avatars)
                .filter(|_| state.dm_screen == Some(DmScreen::Contacts))
                .flat_map(move |friend| {
                    [
                        friend.avatar.as_deref(),
                        cosmetics.decoration(friend.decoration.as_deref()),
                    ]
                })
                .flatten(),
        )
        .chain(state.server_settings.iter().flat_map(|settings| {
            let (first, second) = match &settings.page {
                Some(server_settings::Page::Profile(page)) => (page.original.icon.as_deref(), None),
                Some(server_settings::Page::BoostPerks(page)) => (
                    page.original.banner.as_deref(),
                    page.original.splash.as_deref(),
                ),
                Some(
                    server_settings::Page::Engagement(_)
                    | server_settings::Page::Emoji(_)
                    | server_settings::Page::Stickers(_)
                    | server_settings::Page::Members(_)
                    | server_settings::Page::Roles(_)
                    | server_settings::Page::Invites(_)
                    | server_settings::Page::Safety(_)
                    | server_settings::Page::AuditLog(_)
                    | server_settings::Page::Bans(_)
                    | server_settings::Page::Template(_),
                )
                | None => (None, None),
            };
            let banned = match &settings.page {
                Some(server_settings::Page::Bans(page)) => page.on_page(),
                _ => vec![],
            }
            .into_iter()
            .map(|ban| ban.user.avatar.as_str());
            let listed = match &settings.page {
                Some(server_settings::Page::Members(page)) => page.on_page(),
                _ => &[],
            }
            .iter()
            .map(|member| member.person.avatar.as_str());
            let inviters = match &settings.page {
                Some(server_settings::Page::Invites(page)) => page.invites.as_slice(),
                _ => &[],
            }
            .iter()
            .filter_map(|invite| invite.inviter.as_ref())
            .map(|inviter| inviter.avatar.as_str());
            let logged = match &settings.page {
                Some(server_settings::Page::AuditLog(page)) => Some(page),
                _ => None,
            };
            let moderators = logged
                .into_iter()
                .flat_map(|page| page.actors.iter().map(|(_, user)| user.avatar.as_str()))
                .filter(|avatar| !avatar.is_empty());
            let emojis = match &settings.page {
                Some(server_settings::Page::Emoji(page)) => page.emojis.as_slice(),
                _ => &[],
            }
            .iter()
            .flat_map(|emoji| {
                let uploader = emoji.user.as_ref().map(|user| user.avatar.as_str());
                [Some(emoji.picture.as_str()), uploader]
            })
            .flatten()
            .filter(|url| !url.is_empty());
            let stickers = match &settings.page {
                Some(server_settings::Page::Stickers(page)) => page.stickers.as_slice(),
                _ => &[],
            }
            .iter()
            .flat_map(|sticker| {
                let uploader = sticker.user.as_ref().map(|user| user.avatar.as_str());
                [sticker.picture.as_deref(), uploader]
            })
            .flatten()
            .filter(|url| !url.is_empty());
            let roles = match &settings.page {
                Some(server_settings::Page::Roles(page)) => Some(page),
                _ => None,
            };
            let icons = roles
                .into_iter()
                .flat_map(|page| page.original.roles.iter())
                .filter_map(|role| role.icon.as_deref());
            let members = roles
                .into_iter()
                .flat_map(|page| page.shown_members())
                .map(|member| member.avatar.as_str());
            let found = roles
                .into_iter()
                .flat_map(|page| page.adding.iter())
                .flat_map(|adding| adding.found.iter().chain(&adding.chosen))
                .map(|member| member.avatar.as_str());
            first
                .into_iter()
                .chain(second)
                .chain(icons)
                .chain(emojis)
                .chain(stickers)
                .chain(members)
                .chain(found)
                .chain(banned)
                .chain(listed)
                .chain(inviters)
                .chain(moderators)
        }))
        .chain(state.profile_editor.iter().flat_map(|editor| {
            editor.profile.iter().flat_map(|profile| {
                [
                    &profile.avatar,
                    &profile.banner,
                    &profile.fallback.avatar,
                    &profile.fallback.banner,
                ]
                .into_iter()
                .filter_map(Option::as_deref)
            })
        }))
        .chain(
            state
                .profile
                .iter()
                .chain(&state.panel_profile)
                .flat_map(move |view| {
                    let profile = &view.profile;
                    let effect = cosmetics.effect(profile.effect.as_deref()).and_then(|sku| {
                        state
                            .profile_effects
                            .iter()
                            .find(|effect| effect.sku == sku)
                    });
                    [&profile.avatar, &profile.banner]
                        .into_iter()
                        .chain(
                            profile
                                .servers
                                .iter()
                                .flat_map(|server| [&server.icon, &server.banner]),
                        )
                        .chain(profile.friends.iter().map(|friend| &friend.avatar))
                        .filter_map(Option::as_deref)
                        .chain(cosmetics.decoration(profile.decoration.as_deref()))
                        .chain(tag_badge(cosmetics, &profile.tag))
                        .chain(
                            cosmetics
                                .frame(profile.frame.as_deref())
                                .into_iter()
                                .flat_map(|frame| {
                                    frame.layers.iter().map(|layer| layer.src.as_str())
                                }),
                        )
                        .chain(profile.bio_emoji.iter().map(|emoji| emoji.picture.as_str()))
                        .chain(effect.into_iter().flat_map(move |effect| {
                            effect.still.as_deref().into_iter().chain(
                                effect
                                    .layers
                                    .iter()
                                    .filter(move |_| list_avatars)
                                    .map(|layer| layer.src.as_str()),
                            )
                        }))
                        .chain(profile.badges.iter().flat_map(|badge| {
                            std::iter::once(badge.icon.as_str())
                                .chain(badge.level.iter().map(|level| level.picture.as_str()))
                        }))
                }),
        )
        .chain(
            rooms
                .then(|| state.scoped_rooms())
                .into_iter()
                .flatten()
                .flat_map(|room| &room.people)
                .filter_map(|person| person.avatar.as_deref()),
        )
        .chain(
            state
                .voice
                .participants
                .iter()
                .filter_map(|person| person.avatar.as_deref()),
        )
        .chain(
            timeline
                .iter()
                .filter(move |_| list_avatars)
                .flat_map(move |message| {
                    let reply = message
                        .reply
                        .as_ref()
                        .and_then(|reply| reply.avatar.as_deref());
                    let used = message
                        .used
                        .as_ref()
                        .and_then(|used| used.avatar.as_deref());
                    message
                        .avatar
                        .as_deref()
                        .into_iter()
                        .chain(cosmetics.decoration(message.decoration.as_deref()))
                        .chain(reply)
                        .chain(used)
                        .chain(tag_badge(cosmetics, &message.tag))
                })
                .chain(
                    timeline.iter().flat_map(|message| {
                        message.emoji.iter().map(|emoji| emoji.picture.as_str())
                    }),
                ),
        )
        .chain(
            state
                .members
                .iter()
                .filter(move |_| list_avatars)
                .flatten()
                .flat_map(|members| members.iter())
                .chain(&state.found_members)
                .chain(
                    state
                        .role
                        .iter()
                        .filter(move |_| list_avatars)
                        .flat_map(|role| role.members.iter().flatten()),
                )
                .flat_map(move |member| {
                    [
                        member.avatar.as_deref(),
                        cosmetics.decoration(member.decoration.as_deref()),
                        member
                            .nameplate
                            .as_ref()
                            .filter(|_| !state.hide_nameplates)
                            .map(|plate| &*plate.picture),
                        member.group_icon.as_deref(),
                        member.role_icon.as_deref(),
                        tag_badge(cosmetics, &member.tag),
                    ]
                    .into_iter()
                    .flatten()
                }),
        )
        .chain(
            state
                .new_dm
                .iter()
                .flat_map(NewDm::people)
                .filter_map(|person| person.avatar.as_deref()),
        )
}

fn tag_badge(cosmetics: Cosmetics, tag: &Option<chat::ServerTag>) -> Option<&str> {
    cosmetics.tag(tag.as_ref())?.badge.as_deref()
}

fn is_custom_emoji(url: &str) -> bool {
    url.contains("/emojis/")
}

fn shelved(messages: &[Arc<ChatMessage>]) -> Vec<Arc<ChatMessage>> {
    let mut kept = messages[messages.len().saturating_sub(discord::KEPT_MESSAGES)..].to_vec();
    for message in &mut kept {
        if message
            .attachments
            .iter()
            .any(|file| file.preview.is_some())
        {
            for attachment in &mut Arc::make_mut(message).attachments {
                attachment.preview = None;
            }
        }
    }
    kept
}

impl Application {
    pub fn picture_requested(&self, url: &str) -> bool {
        self.requested_pictures.contains(url)
    }

    pub fn dispatch(&mut self, action: Action) -> Vec<Effect> {
        let composing = matches!(
            action,
            Action::SetDraft(_) | Action::SetEditText(_) | Action::MentionQuery(_)
        );
        let mut effects = self.dispatch_action(action);
        effects.extend(self.send_pending_message());
        effects.extend(self.show_panel_profile());
        if !composing {
            effects.extend(self.request_pictures());
        }
        effects
    }

    pub fn apply(&mut self, event: Event) -> Vec<Effect> {
        let mut effects = self.apply_event(event);
        effects.extend(self.advance_emoji_drop());
        if let Some(room) = self
            .pending_open
            .take_if(|room| self.state.rooms.iter().any(|listed| &listed.id == room))
        {
            effects.extend(self.dispatch(Action::Open(room.clone())));
            if std::mem::take(&mut self.pending_call) {
                effects.extend(self.dispatch(Action::RequestJoinVoice(room)));
            }
        }
        if let Some(room) = self
            .pending_aside
            .take_if(|room| self.state.rooms.iter().any(|listed| &listed.id == room))
        {
            effects.extend(self.dispatch(Action::OpenAside(room)));
        }
        effects.extend(self.send_pending_message());
        effects.extend(self.show_panel_profile());
        effects.extend(self.request_pictures());
        effects
    }

    fn let_go_of_effect_pictures(&mut self) {
        if self.effect_pictures.is_empty() {
            return;
        }
        let state = &self.state;
        let views = || state.profile.iter().chain(&state.panel_profile);
        let mut shown: Vec<&str> = views()
            .map(|view| &view.profile)
            .chain(state.account_profile.as_deref())
            .filter_map(|profile| profile.effect.as_deref())
            .filter_map(|sku| {
                state
                    .profile_effects
                    .iter()
                    .find(|effect| effect.sku == sku)
            })
            .flat_map(|effect| effect.pictures())
            .collect();
        shown.extend(
            views()
                .filter_map(|view| view.profile.frame.as_deref())
                .flat_map(|frame| frame.layers.iter().map(|layer| layer.src.as_str())),
        );
        let banners: Vec<String> = views()
            .map(|view| &view.profile)
            .chain(state.account_profile.as_deref())
            .filter_map(|profile| profile.banner.as_deref())
            .filter_map(chat::moving_picture)
            .collect();
        let (kept, gone): (Vec<String>, Vec<String>) = std::mem::take(&mut self.effect_pictures)
            .into_iter()
            .partition(|url| shown.contains(&url.as_str()) || banners.contains(url));
        self.effect_pictures = kept;
        for url in &gone {
            self.state.pictures.remove(url);
            self.requested_pictures.remove(url);
        }
        if !gone.is_empty() {
            self.state.picture_changes += 1;
        }
    }

    fn request_pictures(&mut self) -> Vec<Effect> {
        self.let_go_of_effect_pictures();
        let state = &self.state;
        let rooms_changed =
            !self
                .pictured_rooms
                .as_ref()
                .is_some_and(|(changes, navigation, selected)| {
                    *changes == state.list_changes
                        && *navigation == state.navigation
                        && *selected == state.selected
                });
        let timeline_changed = !Arc::ptr_eq(&self.pictured_timeline, &state.messages);
        let timeline = if !timeline_changed {
            &[][..]
        } else {
            visible_range(&state.messages, &self.visible_messages)
                .map_or(&[][..], |range| &state.messages[range])
        };
        let mut wanted = Vec::new();
        for url in pictures_on_screen(state, timeline, false, rooms_changed) {
            if !self.requested_pictures.contains(url) {
                self.requested_pictures.insert(url.to_owned());
                self.let_go_emoji.remove(url);
                wanted.push(url.to_owned());
            }
        }
        self.pictured_timeline = self.state.messages.clone();
        if rooms_changed {
            self.pictured_rooms = Some((
                self.state.list_changes,
                self.state.navigation.clone(),
                self.state.selected.clone(),
            ));
        }
        if let Some(aside) = &self.state.aside
            && !Arc::ptr_eq(&self.pictured_aside, &aside.messages)
        {
            for url in pictures_on_screen(state, &aside.messages, false, false) {
                if !self.requested_pictures.contains(url) {
                    self.requested_pictures.insert(url.to_owned());
                    self.let_go_emoji.remove(url);
                    wanted.push(url.to_owned());
                }
            }
            self.pictured_aside = aside.messages.clone();
        }
        let mut effects = rooms::picture_effects(wanted);
        if timeline_changed {
            effects.extend(self.bridge_media_wanted());
        }
        effects
    }

    fn unload_emoji_pictures(&mut self) -> Vec<Effect> {
        let (went, called_off) = self.unload_emoji_pictures_but(&HashSet::new());
        if went {
            self.state.picture_changes += 1;
        }
        Self::call_off_pictures(called_off)
    }

    fn keep_emoji_pictures(&mut self, keep: Vec<String>) -> Vec<Effect> {
        let keep: HashSet<String> = keep.into_iter().collect();
        let (_, called_off) = self.unload_emoji_pictures_but(&keep);
        Self::call_off_pictures(called_off)
    }

    #[cfg_attr(
        not(feature = "discord"),
        allow(
            clippy::needless_pass_by_ref_mut,
            reason = "builds with Discord change it"
        )
    )]
    fn cache_emoji_pictures(&mut self) -> Vec<Effect> {
        #[cfg(feature = "discord")]
        {
            if self.emoji_cache_current {
                return Vec::new();
            }
            self.emoji_cache_current = true;
            let urls: Vec<String> = self
                .emoji_sets()
                .into_iter()
                .flat_map(|set| set.emoji)
                .map(|emoji| emoji.picture)
                .filter(|url| !url.is_empty() && self.emoji_prefetched.insert(url.clone()))
                .collect();
            if !urls.is_empty() {
                tracing::info!(pictures = urls.len(), "prefetching custom emoji pictures");
                return vec![Effect::Backend(Command::Discord(
                    DiscordCommand::PrefetchPictures(urls),
                ))];
            }
        }
        Vec::new()
    }

    fn unload_emoji_pictures_but(&mut self, keep: &HashSet<String>) -> (bool, Vec<String>) {
        let messages = &self.state.messages;
        let timeline =
            visible_range(messages, &self.visible_messages).map_or(&messages[..], |range| {
                let start = range.start().saturating_sub(PICTURED_AROUND);
                &messages[start..(range.end() + 1 + PICTURED_AROUND).min(messages.len())]
            });
        let aside = self
            .state
            .aside
            .as_ref()
            .map_or(&[][..], |aside| aside.messages.as_slice());
        let frequent = self.frequent_reactions(4);
        let frequent: Vec<String> = self
            .emoji_by_id(
                &frequent
                    .iter()
                    .filter_map(|key| key.rsplit_once(':').map(|(_, id)| id))
                    .collect(),
            )
            .into_iter()
            .map(|emoji| emoji.picture)
            .collect();
        let shown: HashSet<&str> = timeline
            .iter()
            .chain(aside)
            .flat_map(|message| &message.emoji)
            .chain(self.state.topic.iter().flat_map(|topic| &topic.emoji))
            .map(|emoji| emoji.picture.as_str())
            .chain(frequent.iter().map(String::as_str))
            .collect();
        let kept = |url: &String| {
            !is_custom_emoji(url) || shown.contains(url.as_str()) || keep.contains(url)
        };
        let before = self.state.pictures.len();
        self.state.pictures.retain(|url, _| kept(url));
        let pictures = &self.state.pictures;
        let called_off: Vec<String> = self
            .requested_pictures
            .iter()
            .filter(|url| !kept(url) && !pictures.contains_key(*url))
            .cloned()
            .collect();
        self.requested_pictures.retain(|url| kept(url));
        self.let_go_emoji.extend(called_off.iter().cloned());
        self.emoji_pictures = self
            .state
            .pictures
            .keys()
            .filter(|url| is_custom_emoji(url))
            .count();
        (self.state.pictures.len() != before, called_off)
    }

    fn call_off_pictures(urls: Vec<String>) -> Vec<Effect> {
        if urls.is_empty() {
            return Vec::new();
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::CancelPictures(urls),
        ))]
    }

    fn keep_picture(&mut self, url: String, picture: Arc<Picture>) {
        if self.let_go_emoji.remove(&url) {
            return;
        }
        let emoji = is_custom_emoji(&url);
        if url.ends_with(chat::EFFECT_PICTURE)
            || chat::is_frame_layer(&url)
            || (url.contains("/banners/") && url.contains(".gif?"))
        {
            self.effect_pictures.push(url.clone());
        }
        if self.state.pictures.insert(url, picture).is_none() && emoji {
            self.emoji_pictures += 1;
        }
        self.state.picture_changes += 1;
        let others = self.state.pictures.len() - self.emoji_pictures;
        if others <= KEPT_PICTURES.max(2 * self.pictures_kept) {
            return;
        }
        let aside = self
            .state
            .aside
            .as_ref()
            .map(|aside| aside.messages.as_slice());
        let messages = &self.state.messages;
        let timeline =
            visible_range(messages, &self.visible_messages).map_or(&messages[..], |range| {
                let start = range.start().saturating_sub(PICTURED_AROUND);
                &messages[start..(range.end() + 1 + PICTURED_AROUND).min(messages.len())]
            });
        let shown: HashSet<String> = pictures_on_screen(&self.state, timeline, true, true)
            .chain(
                aside
                    .into_iter()
                    .flat_map(|aside| pictures_on_screen(&self.state, aside, true, false)),
            )
            .flat_map(|url| [Some(url.to_owned()), chat::moving_twin(url)])
            .flatten()
            .collect();
        let kept = |url: &String| shown.contains(url) || is_custom_emoji(url);
        self.state.pictures.retain(|url, _| kept(url));
        let pictures = &self.state.pictures;
        self.requested_pictures
            .retain(|url| kept(url) || pictures.contains_key(url));
        self.pictures_kept = self.state.pictures.len() - self.emoji_pictures;
    }

    fn dispatch_action(&mut self, action: Action) -> Vec<Effect> {
        match action {
            Action::UseButton { item, custom_id } => self.use_button(item, custom_id),
            Action::OpenSelect { item, custom_id } => self.open_select(item, custom_id),
            Action::OpenModalSelect(index) => self.open_modal_select(index),
            Action::ToggleSelect(index) => self.toggle_select(index),
            Action::SearchSelect(query) => self.search_select(query),
            Action::SubmitSelect => self.submit_select(),
            Action::CloseSelect => self.close_select(),
            Action::SetModalField { index, value } => self.set_modal_field(index, value),
            Action::AddModalFiles { index, files } => self.add_modal_files(index, files),
            Action::RemoveModalFile { index, file } => self.remove_modal_file(index, file),
            Action::SubmitModal => self.submit_modal(),
            Action::SlashQuery(_)
            | Action::PickCommand(_)
            | Action::SetCommandOption { .. }
            | Action::RunAppCommand { .. }
            | Action::AskAppCommands
            | Action::FocusCommandOption(_)
            | Action::CloseCommand(_) => self.command_action(action),
            Action::DismissEphemeral(item) => self.dismiss_ephemeral(item),
            Action::CloseModal => {
                if self
                    .state
                    .interaction_modal
                    .as_ref()
                    .is_none_or(|modal| modal.nonce.is_none())
                {
                    self.state.interaction_modal = None;
                }
                vec![]
            }
            Action::VisibleMessages { .. } if self.state.preview => vec![],
            Action::VisibleMessages {
                room,
                items,
                at_end,
            } if self
                .state
                .aside
                .as_ref()
                .is_some_and(|aside| aside.room == room) =>
            {
                if self.aside_visible == items {
                    return vec![];
                }
                self.aside_visible.clone_from(&items);
                vec![Effect::Backend(Command::VisibleMessages {
                    room,
                    items,
                    at_end,
                })]
            }
            Action::VisibleMessages {
                room,
                items,
                at_end,
            } => {
                if self.state.selected.as_ref() != Some(&room) || self.visible_messages == items {
                    return vec![];
                }
                self.visible_messages.clone_from(&items);
                self.pictured_timeline = Arc::new(Vec::new());
                vec![Effect::Backend(Command::VisibleMessages {
                    room,
                    items,
                    at_end,
                })]
            }
            Action::Navigate(navigation) => self.navigate(navigation),
            Action::OpenDmScreen(screen) => self.open_dm_screen(screen),
            Action::BrowseChannels => self.open_browse(),
            Action::BrowseFollow { room, follow } => self.browse_follow(room, follow),
            Action::MessagePerson(user) => self.message_person(user),
            Action::MessageFromProfile { user, text } => self.message_from_profile(user, text),
            Action::ShowProfilePanel(shown) => {
                self.state.profile_panel = shown;
                self.show_panel_profile()
            }
            Action::Open(id) => self.open(id, false),
            Action::PrefetchHistory(id) => self.prefetch_history(id),
            Action::PrefetchServer(id) => self.prefetch_server(id),
            Action::OpenChat(id) => self.open(id, true),
            Action::ShowVoiceChat(chat) => self.show_voice_chat(chat),
            Action::GoToCall => self.go_to_call(),
            Action::OpenAside(id) => self.open_aside(id),
            Action::CloseAside => self.close_aside(),
            Action::ExpandAside => self.expand_aside(),
            Action::AsideEarlier => self.aside_earlier(),
            Action::SetAsideDraft(body) => match self.state.aside.as_ref() {
                Some(aside) => self.set_draft_in(aside.room.clone(), body),
                None => vec![],
            },
            Action::SendAside => self.send_aside(),
            Action::CancelAsideCompose => {
                if let Some(aside) = self.state.aside.as_ref().map(|aside| aside.room.clone()) {
                    self.finish_compose(&aside);
                }
                vec![]
            }
            Action::StageAside(paths) => {
                self.stage_aside(paths);
                vec![]
            }
            Action::UnstageAside(index) => match self.state.aside.as_ref() {
                Some(aside) => self.unstage_in(aside.room.clone(), index),
                None => vec![],
            },
            Action::ToggleAsideSpoiler(index) => match self.state.aside.as_ref() {
                Some(aside) => self.toggle_spoiler_in(aside.room.clone(), index),
                None => vec![],
            },
            Action::SelectRoom(id) => self.select_room(id),
            Action::MarkRead(id) => self.mark_read(id),
            Action::EditLast => self.edit_last(),
            Action::OpenNewDm => self.open_new_dm(),
            Action::NewDmQuery(query) => {
                let Some(new_dm) = &mut self.state.new_dm else {
                    return vec![];
                };
                new_dm.query.clone_from(&query);
                new_dm.error = None;
                vec![Effect::Backend(Command::FindPeople { query })]
            }
            Action::StartDm(contact) => self.start_dm(contact),
            Action::ToggleNewDm(id) => self.toggle_new_dm(id),
            Action::StartNewDm => self.start_new_dm(),
            Action::CloseNewDm => {
                self.state.new_dm = None;
                vec![]
            }
            Action::MentionQuery(query) => self.mention_query(query),
            Action::SetDraft(body) => self.set_draft(body),
            Action::Send => self.send(),
            Action::Reply(item) => self.reply(item),
            Action::Edit(item) => self.begin_edit(item),
            Action::SetEditText(text) => self.set_edit_text(text),
            Action::SaveEdit => self.save_edit(),
            Action::CancelEdit => self.cancel_edit(),
            Action::CancelCompose => {
                if let Some(id) = self.state.selected.clone() {
                    self.finish_compose(&id);
                }
                vec![]
            }
            Action::React { item, key } => self.react(item, key),
            Action::RequestDelete(item) => self.request_delete(item),
            Action::DeleteNow(item) => self.delete_now(item),
            Action::Vote { item, answers } => self.vote(item, answers),
            Action::OpenPollDraft => self.open_poll_draft(),
            Action::EditPoll(edit) => self.edit_poll(edit),
            Action::PostPoll => self.post_poll(),
            Action::ClosePollDraft => {
                self.state.poll_draft = None;
                vec![]
            }
            Action::AskEndPoll(item) => self.ask_end_poll(item),
            Action::CancelEndPoll => {
                self.state.confirm_end_poll = None;
                vec![]
            }
            Action::EndPoll => self.end_poll(),
            Action::ShowVoters { item, answer } => self.show_voters(item, answer),
            Action::PinMessage(item) => self.pin_message(item),
            Action::MarkUnread(item) => self.mark_unread(item),
            Action::StartForward(item) => self.start_forward(item),
            Action::ChooseForward(target) => self.choose_forward(target),
            Action::SearchForward(query) => self.search_forward(query),
            Action::Forward(note) => self.forward(note),
            Action::CloseForward => {
                self.state.forwarding = None;
                vec![]
            }
            Action::ToggleSwitcher => self.toggle_switcher(),
            Action::SearchSwitcher(query) => {
                if let Some(switcher) = &mut self.state.switcher {
                    *switcher = query;
                }
                vec![]
            }
            Action::SwitchTo(id) => self.switch_to(id),
            Action::CloseSwitcher => {
                self.state.switcher = None;
                vec![]
            }
            Action::DismissVoteRefusal => {
                self.state.vote_refused = None;
                vec![]
            }
            Action::CancelDelete => {
                self.state.confirm_delete = None;
                vec![]
            }
            Action::ConfirmDelete => self.confirm_delete(),
            Action::Retry(item) if item.starts_with("c:") => self.retry_command(&item),
            Action::Retry(item) => {
                self.queue_action(item, |room, item| Command::Retry { room, item })
            }
            Action::CancelSend(item) if item.starts_with("c:") => {
                self.cancel_command(&item);
                vec![]
            }
            Action::CancelSend(item) => {
                self.queue_action(item, |room, item| Command::Cancel { room, item })
            }
            Action::Stage(paths) => {
                self.stage(paths);
                vec![]
            }
            Action::Unstage(index) => self.unstage(index),
            Action::ToggleSpoiler(index) => self.toggle_spoiler(index),
            Action::SaveAttachment { item, index, path } => self.save_attachment(item, index, path),
            Action::BridgeFetch { item, index } => self.bridge_fetch(item, index),
            Action::TrustMedia { room, trusted } => self.bridge_trust(room, trusted),
            Action::ProtectMedia(protect) => {
                vec![Effect::Backend(Command::Bridge(
                    selixyyap_model::bridges::BridgeCommand::Protect(protect),
                ))]
            }
            Action::CopyAttachment { item, index } => self.copy_attachment(item, index),
            Action::ViewImage { item, index } => self.view_image(item, index),
            Action::PlayVideo {
                item,
                index,
                width,
                height,
            } => self.play_video(item, index, (width, height)),
            Action::Video(command) => {
                if command == chat::VideoCommand::Stop {
                    self.state.video = None;
                }
                vec![Effect::Backend(Command::Video(command))]
            }
            Action::ToggleVoiceMessage(item) => self.toggle_voice_message(item),
            Action::MoveVoiceMessage(item, fraction) => self.move_voice_message(item, fraction),
            Action::CycleVoiceMessageSpeed => {
                let speed = &mut self.state.voice_tuning.speed;
                *speed = if *speed < 1.25 {
                    1.5
                } else if *speed < 1.75 {
                    2.0
                } else {
                    1.0
                };
                self.tune_voice_message()
            }
            Action::VoiceMessageVolume(volume) => {
                let tuning = &mut self.state.voice_tuning;
                let volume = volume.clamp(0.0, 1.0);
                tuning.muted = volume == 0.0;
                if volume > 0.0 {
                    tuning.volume = volume;
                }
                self.tune_voice_message()
            }
            Action::MuteVoiceMessages(muted) => {
                self.state.voice_tuning.muted = muted;
                self.tune_voice_message()
            }
            Action::StepImage(step) => self.step_image(step),
            Action::CloseImage => {
                self.state.viewer = None;
                vec![]
            }
            Action::DismissNotice => {
                self.state.notice = None;
                vec![]
            }
            Action::DismissToast => {
                self.state.toast = None;
                vec![]
            }
            Action::Jump(item) => self.jump(item, false),
            Action::JumpInRoom { room, item } => self.jump_in_room(room, item),
            Action::JumpToUnread => match self.state.first_unread.clone() {
                Some(item) => self.jump(item, true),
                None => vec![],
            },
            Action::Reading(reading) => {
                self.state.reading = reading;
                self.read_latest()
            }
            Action::Later => self.later(),
            Action::JumpToPresent => self.jump_to_present(),
            Action::LoadPictures(urls) => self.load_pictures(urls),
            Action::LoadPicturesFirst(urls) => self.load_pictures_first(urls),
            Action::UnloadEmojiPictures => self.unload_emoji_pictures(),
            Action::KeepEmojiPictures(keep) => self.keep_emoji_pictures(keep),
            Action::CacheEmojiPictures => self.cache_emoji_pictures(),
            Action::Earlier => self.earlier(),
            Action::Restore => {
                if self.state.busy || self.state.account.is_some() || self.state.preview {
                    vec![]
                } else {
                    self.start(chat::Start::Restore)
                }
            }
            Action::Reconnect => {
                if self.state.busy || self.state.preview || self.state.account.is_none() {
                    vec![]
                } else {
                    vec![Effect::Backend(Command::Discord(DiscordCommand::Reconnect))]
                }
            }
            Action::Logout => self.logout(),
            Action::Preview => self.start_preview(),
            Action::RequestJoinVoice(id) => self.request_join_voice(id),
            Action::StartVideoCall(id) => self.request_video_call(id),
            Action::NavigateBack => self.walk_history(true),
            Action::NavigateForward => self.walk_history(false),
            Action::AcceptCall(id) => self.accept_call(id),
            Action::DeclineCall(room) => vec![Effect::Backend(Command::Discord(
                DiscordCommand::DeclineCall { room },
            ))],
            Action::Befriend(user) => match self.state.relation(&user) {
                Relation::Stranger | Relation::Incoming if !self.state.is_blocked(&user) => {
                    vec![Effect::Backend(Command::Discord(DiscordCommand::Friend {
                        user,
                        add: true,
                    }))]
                }
                _ => vec![],
            },
            Action::RemoveFriendRequest(user) => match self.state.relation(&user) {
                Relation::Incoming | Relation::Outgoing => {
                    vec![Effect::Backend(Command::Discord(DiscordCommand::Friend {
                        user,
                        add: false,
                    }))]
                }
                _ => vec![],
            },
            Action::Pin { room, pinned } => self.pin(room, pinned),
            Action::MovePinned { room, onto } => self.move_pinned(&room, &onto),
            Action::Archive { id, archived } => self.archive(id, archived),
            Action::SetArchived(ids) => self.set_archived(ids),
            Action::SetArchiveFolder(id) => {
                self.state.archive_folder = id;
                vec![]
            }
            Action::OpenArchives => self.open_archives(),
            Action::SetPinned(pinned) => {
                self.state.pinned = pinned;
                self.state.people_changed();
                vec![]
            }
            Action::SetGroupLayout { places, notify } => self.set_group_layout(places, notify),
            Action::CloseDm(room) => self.close_dm(room),
            Action::ShowPins(shown) => self.show_pins(shown),
            Action::HoverReaction(hovered) => self.hover_reaction(hovered),
            Action::OpenGifs => self.open_gifs(),
            Action::OpenStickers => self.open_stickers(),
            Action::CloseStickers => self.close_stickers(),
            Action::StickersShown(shown) => self.stickers_shown(shown),
            Action::SearchStickers(query) => self.search_stickers(query),
            Action::PickSticker(id) => self.pick_sticker(id),
            Action::FavoriteSticker(id) => self.favorite_sticker(id),
            Action::FavoriteEmoji(key) => self.favorite_emoji(key),
            Action::WantedPictures(urls) => self.wanted_pictures(urls),
            Action::CloseGifs => self.close_gifs(),
            Action::SearchGifs(query) => self.search_gifs(query),
            Action::ShowGifs(view) => self.show_gifs(view),
            Action::SearchGifCategory(name) => self.search_gif_category(name),
            Action::GifsShown { shown, near_end } => self.gifs_shown(shown, near_end),
            Action::PickGif { url, insert } => self.pick_gif(url, insert),
            Action::FavoriteGif(url) => self.favorite_gif(url),
            Action::FavoriteMessageGif { item, index } => self.favorite_message_gif(item, index),
            Action::LoadFavoriteGifs => self.load_favorite_gifs(),
            Action::ShowReactions { item, key } => self.show_reactions(item, key),
            Action::CloseReactions => self.close_reactions(),
            Action::ShowReactors(key) => self.show_reactors(key),
            Action::MoreReactors => self.more_reactors(),
            Action::RemoveReactor(user) => self.remove_reactor(user),
            Action::ShowThreads(shown) => self.show_threads(shown),
            Action::SearchThreads(query) => self.search_threads(query),
            Action::MoreThreads => self.more_threads(),
            Action::SearchPosts(query) => self.search_posts(query),
            Action::SortPosts(by_creation) => {
                self.sort_posts(by_creation);
                vec![]
            }
            Action::MorePosts => self.more_posts(),
            Action::NewPost => {
                self.open_new_post();
                vec![]
            }
            Action::WriteNewPost { title, body } => {
                self.write_new_post(title, body);
                vec![]
            }
            Action::TogglePostTag(tag) => {
                self.toggle_post_tag(tag);
                vec![]
            }
            Action::CreatePost => self.create_post(),
            Action::OpenNewEvent(place) => {
                self.open_new_event(place);
                vec![]
            }
            Action::WriteNewEvent { field, text } => {
                self.write_new_event(field, text);
                vec![]
            }
            Action::CreateNewEvent => self.create_new_event(),
            Action::CloseNewEvent => {
                self.close_new_event();
                vec![]
            }
            Action::OpenServerPrivacy(place) => {
                self.state.server_privacy = discord::parse_server(&place).map(str::to_owned);
                vec![]
            }
            Action::CloseServerPrivacy => {
                self.state.server_privacy = None;
                vec![]
            }
            Action::ReportMessage => vec![Effect::OpenPage(selixyyap_model::links::REPORT.into())],
            Action::CloseNewPost => {
                self.close_new_post(false);
                vec![]
            }
            Action::LeaveNewPost => {
                self.close_new_post(true);
                vec![]
            }
            Action::StayInNewPost => {
                if let Some(post) = &mut self.state.new_post {
                    post.leaving = false;
                }
                vec![]
            }
            Action::NewThread { message, from } => self.open_new_thread(message, from),
            Action::WriteNewThread { name, body } => {
                self.write_new_thread(name, body);
                vec![]
            }
            Action::SetThreadPrivate(private) => {
                self.set_thread_private(private);
                vec![]
            }
            Action::CreateThread => self.create_thread(),
            Action::CloseNewThread => {
                self.close_new_thread(false);
                vec![]
            }
            Action::LeaveNewThread => {
                self.close_new_thread(true);
                vec![]
            }
            Action::StayInNewThread => {
                if let Some(form) = &mut self.state.new_thread {
                    form.leaving = false;
                }
                vec![]
            }
            Action::Search(query) => self.search(query),
            Action::OpenInbox => self.open_inbox(),
            Action::InboxTab(tab) => {
                self.show_inbox_tab(tab);
                vec![]
            }
            Action::CloseInbox => {
                self.close_inbox();
                vec![]
            }
            Action::OpenFromInbox { room, item } => self.open_from_inbox(room, item),
            Action::MarkInboxRead => self.mark_inbox_read(),
            Action::DeleteMention(item) => self.delete_mention(item),
            Action::MoreResults => self.more_results(),
            Action::OpenAddPeople => self.open_add_people(),
            Action::AddPeopleQuery(query) => {
                if let Some(picker) = &mut self.state.add_people {
                    picker.query = query;
                }
                vec![]
            }
            Action::ChoosePerson(user) => self.choose_person(user),
            Action::AddPeople => self.add_people(),
            Action::CloseAddPeople => {
                self.state.add_people = None;
                vec![]
            }
            Action::MuteDm { room, muting } => self.mute_dm(room, muting),
            Action::ChangeNotifications { place, change } => {
                self.change_notifications(place, change)
            }
            Action::PinChannel { room, pinned } => self.pin_channel(room, pinned),
            Action::MoveChannel { room, landing } => self.move_channel(room, landing),
            Action::MoveServer { server, drop } => self.move_server(server, drop),
            Action::AnswerMoveSync(sync) => self.answer_move_sync(sync),
            Action::FollowChannel { room, follow } => self.follow_channel(room, follow),
            Action::ShowAllChannels { server, show } => self.show_all_channels(server, show),
            Action::JoinThread {
                room,
                join,
                location,
            } => self.join_thread(room, join, location),
            Action::OpenInvite(place) => self.open_invite(place),
            Action::MakeInvite { max_age, max_uses } => self.make_invite(max_age, max_uses),
            Action::CloseInvite => {
                self.state.invite = None;
                vec![]
            }
            Action::InviteToServer { user, server } => self.invite_to_server(user, server),
            Action::OpenJoinServer => self.open_join(),
            Action::FindInvite(typed) => self.find_invite(typed),
            Action::OpenInviteLink(code) => self.open_invite_link(code),
            Action::JoinServer => self.join_server(),
            Action::OpenJoinCaptcha => self.open_join_captcha(),
            Action::OpenJoinForm => self.open_join_form(),
            Action::OpenCreateServer => self.open_create_server(),
            Action::CloseCreateServer => self.close_create_server(),
            Action::ChooseServerTemplate(template) => self.choose_server_template(template),
            Action::ChooseServerPurpose(purpose) => self.choose_server_purpose(purpose),
            Action::BackServerStep => self.back_server_step(),
            Action::PickServerIcon(path) => self.pick_server_icon(path),
            Action::CreateServer(name) => self.create_server(name),
            Action::CloseJoin => {
                self.state.join = None;
                vec![]
            }
            Action::OpenEventLink { guild, event } => self.open_event_link(guild, event),
            Action::ToggleEventInterest => self.toggle_event_interest(),
            Action::CloseEvent => {
                self.state.scheduled_event = None;
                vec![]
            }
            Action::OpenGiftLink(code) => self.open_gift_link(code),
            Action::RedeemGift => self.redeem_gift(),
            Action::OpenGiftInBrowser => self.open_gift_in_browser(),
            Action::GiftShop(input) => self.gift_shop_input(input),
            Action::CloseGift => {
                self.state.gift = None;
                vec![]
            }
            Action::OpenOAuthLink(query) => self.open_oauth_link(query),
            Action::ChooseOAuthGuild(guild) => self.choose_oauth_guild(guild),
            Action::AuthorizeOAuth => self.authorize_oauth(),
            Action::CloseOAuth => {
                self.state.oauth = None;
                vec![]
            }
            Action::NewChannel { place, kind } => self.new_channel(place, kind),
            Action::AskChannel(ask) => self.ask_channel(ask),
            Action::OpenChannelSettings(room) => self.open_channel_settings(room),
            Action::ChannelSettings(input) => self.channel_input(input),
            Action::SaveChannel {
                kind,
                settings,
                private,
            } => self.save_channel(kind, settings, private),
            Action::CloseChannelDialog => {
                self.state.channel_dialog = None;
                vec![]
            }
            Action::AskLeaveServer(server) => self.ask_leave(server),
            Action::AskLeaveGroup(room) => self.ask_leave_group(room),
            Action::ToggleSilentLeave => {
                if let Some(dialog) = self
                    .state
                    .leave
                    .as_mut()
                    .filter(|dialog| dialog.group && !dialog.leaving)
                {
                    dialog.silent = !dialog.silent;
                }
                vec![]
            }
            Action::Leave => self.leave(),
            Action::CloseLeave => {
                self.state.leave = None;
                vec![]
            }
            Action::EditProfile => self.edit_profile(),
            Action::EditServerProfile(place) => self.edit_server_profile(place),
            Action::WriteProfile { field, text } => {
                self.write_profile(field, text);
                vec![]
            }
            Action::PickProfilePicture { kind, path } => self.pick_profile_picture(kind, path),
            Action::ResetProfilePicture(kind) => {
                self.reset_profile_picture(kind);
                vec![]
            }
            Action::UndoProfileEdits => {
                self.undo_profile_edits();
                vec![]
            }
            Action::SaveProfile => self.save_profile(),
            Action::UnlockNitro => self.unlock_nitro(),
            Action::CloseProfileEditor => {
                self.state.profile_editor_changed();
                self.state.profile_editor = None;
                vec![]
            }
            Action::OpenServerSettings(place) => self.open_server_settings(place),
            Action::ServerSettingsSection(section) => self.server_settings_section(section),
            Action::WriteServerSetting { field, text } => {
                self.write_server_setting(field, text);
                vec![]
            }
            Action::ToggleServerSetting(toggle) => {
                self.toggle_server_setting(toggle);
                vec![]
            }
            Action::ChooseServerSetting(choice) => self.choose_server_setting(choice),
            Action::PickServerPicture { kind, path } => self.pick_server_picture(kind, path),
            Action::RemoveServerPicture(kind) => {
                self.remove_server_picture(kind);
                vec![]
            }
            Action::UndoServerSettings => {
                self.undo_server_settings();
                vec![]
            }
            Action::SaveServerSettings => self.save_server_settings(),
            Action::Roles(input) => self.role_input(input),
            Action::Emoji(input) => self.emoji_input(input),
            Action::Stickers(input) => self.sticker_input(input),
            Action::Members(input) => self.member_input(input),
            Action::Ownership(input) => self.ownership_input(input),
            Action::ReadBoostOffer => self.read_boost_offer(),
            Action::ServerTemplate(input) => self.template_input(input),
            Action::DropEmojis(paths) => self.drop_emojis(paths),
            Action::Invites(input) => self.invite_input(input),
            Action::Bans(input) => self.ban_input(input),
            Action::AuditLog(input) => self.audit_log_input(input),
            Action::CloseServerSettings => {
                self.close_server_settings();
                vec![]
            }
            Action::ChooseMfa(method) => self.choose_mfa(method),
            Action::WriteMfa(code) => {
                self.write_mfa(code);
                vec![]
            }
            Action::ResendMfa => self.resend_mfa(),
            Action::ConfirmMfa => self.confirm_mfa(),
            Action::CancelMfa => self.cancel_mfa(),
            Action::ChangeRelationship {
                user,
                change,
                location,
            } => self.change_relationship(user, change, location),
            Action::AskPerson {
                user,
                ask,
                location,
            } => self.ask_person(user, ask, location),
            Action::AnswerPerson(text) => self.answer_person(text),
            Action::ClosePersonDialog => {
                self.state.person_dialog = None;
                vec![]
            }
            Action::MentionPerson(user) => self.mention_person(user),
            Action::CallPerson(user) => self.call_person(user),
            Action::SaveNote { user, note } => self.save_note(user, note),
            Action::AskMember { place, user, ask } => self.ask_member(place, user, ask),
            Action::ChoosePersonOption(choice) => {
                if let Some(dialog) = &mut self.state.person_dialog {
                    dialog.choice = choice;
                }
                vec![]
            }
            Action::ChangeMember {
                place,
                user,
                change,
            } => self.change_member(place, user, change),
            Action::LinkDiscord => {
                let linked = self.state.discord_linked && !self.state.adding_account;
                if self.state.preview || linked || !cfg!(feature = "discord") {
                    return vec![];
                }
                self.state.discord_link = Some(DiscordLink::Starting);
                vec![Effect::LinkDiscord]
            }
            Action::LinkDiscordToken(token) => {
                let linked = self.state.discord_linked && !self.state.adding_account;
                if self.state.preview || linked || !cfg!(feature = "discord") {
                    return vec![];
                }
                if token.trim().is_empty() {
                    return vec![];
                }
                self.state.discord_link = Some(DiscordLink::Checking);
                vec![Effect::LinkDiscordToken(token)]
            }
            Action::OpenDiscordCaptcha => match (
                &self.state.discord_link,
                &self.state.discord_sign_in.captcha,
            ) {
                (Some(DiscordLink::Captcha(page)), _) | (_, Some(page)) => {
                    vec![Effect::OpenPage(page.clone())]
                }
                _ => vec![],
            },
            Action::SignInDiscord {
                login,
                password,
                undelete,
            } => self.sign_in(selixyyap_model::discord_link::SignIn::Password {
                login,
                password,
                undelete,
            }),
            Action::ConfirmDiscordMfa(code) => self.confirm_sign_in_code(code),
            Action::ChooseMfaMethod(method) => self.choose_mfa_method(method),
            Action::SignInBack => {
                self.state.discord_sign_in = DiscordSignIn::default();
                vec![]
            }
            Action::AddDiscordAccount(adding) => self.add_account(adding),
            Action::SwitchDiscordAccount(id) => self.switch_account(id),
            Action::ForgetDiscordAccount(id) => self.forget_account(id),
            Action::CheckDiscordAccounts => self.check_accounts(),
            Action::ManageDiscordAccounts(open) => {
                self.state.manage_accounts = open && self.state.discord_linked;
                vec![]
            }
            Action::CancelDiscordLink => match self.state.discord_link.take() {
                Some(_) => vec![Effect::StopDiscordLink],
                None => vec![],
            },
            Action::Contacts(edit) => self.contact_edit(edit),
            Action::Social(ask) => self.social_ask(ask),
            Action::BridgeWarn(network) => self.bridge_warn(network),
            Action::BridgeLink(network) => self.bridge_link(network),
            Action::BridgeAnswer { network, answer } => self.bridge_answer(network, answer),
            Action::BridgeCancel(network) => self.bridge_cancel(network),
            Action::BridgeUnlink(network) => self.bridge_unlink(network),
            Action::BridgeResync(network) => self.bridge_resync(network),
            Action::BridgePlugins(programs) => self.bridge_plugins(programs),
            Action::UnlinkDiscord => {
                if self.state.discord_linked && self.state.account.is_some() {
                    vec![Effect::Backend(Command::Discord(DiscordCommand::Unlink))]
                } else {
                    vec![]
                }
            }
            Action::OpenAddFriend => {
                if self.state.discord_user.is_some() {
                    self.state.add_friend = Some(AddFriend::default());
                }
                vec![]
            }
            Action::AddFriend(username) => self.add_friend(username),
            Action::CloseAddFriend => {
                self.state.add_friend = None;
                vec![]
            }
            Action::OpenStatusEditor => {
                if self.state.discord_user.is_some() {
                    self.state.status_editor = Some(StatusEditor::default());
                }
                vec![]
            }
            Action::SetCustomStatus {
                emoji,
                text,
                clear_after,
            } => self.set_custom_status(emoji, text, clear_after),
            Action::ClearCustomStatus => self.save_status(None),
            Action::CloseStatusEditor => {
                self.state.status_editor = None;
                vec![]
            }
            Action::SetStatus(status) => {
                if self.state.preview
                    || self.state.discord_user.is_none()
                    || self.state.discord_presence.as_ref() == Some(&status)
                {
                    return vec![];
                }
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::SetStatus(status),
                ))]
            }
            Action::SetStatusFor(status, for_ms) => {
                if self.state.preview || self.state.discord_user.is_none() {
                    return vec![];
                }
                let now_ms = chrono::Utc::now().timestamp_millis().max(0) as u64;
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::SetStatusUntil {
                        status,
                        until_ms: now_ms + for_ms,
                    },
                ))]
            }
            Action::ShowGame(shown) => {
                if self.state.preview
                    || self.state.discord_user.is_none()
                    || self.state.discord_show_game == shown
                {
                    return vec![];
                }
                self.state.discord_show_game = shown;
                vec![Effect::Backend(Command::Discord(DiscordCommand::ShowGame(
                    shown,
                )))]
            }
            Action::Display(edit) => {
                if self.state.preview || self.state.discord_user.is_none() {
                    return vec![];
                }
                let display = self.state.discord_display;
                self.state.discord_display = display.merged(edit.shown());
                vec![Effect::Backend(Command::Discord(DiscordCommand::Display(
                    edit,
                )))]
            }
            Action::StreamPreviews(shown) => {
                if self.state.preview
                    || self.state.discord_user.is_none()
                    || self.state.stream_previews_disabled != shown
                {
                    return vec![];
                }
                self.state.stream_previews_disabled = !shown;
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::StreamPreviews(shown),
                ))]
            }
            Action::CountDevices => vec![Effect::Backend(Command::Discord(
                DiscordCommand::CountDevices,
            ))],
            Action::ReadStanding => vec![Effect::Backend(Command::Discord(
                DiscordCommand::ReadStanding,
            ))],
            Action::ReadEmails => vec![Effect::Backend(Command::Discord(
                DiscordCommand::ReadEmails,
            ))],
            Action::SetEmails(changes) => self.set_emails(changes),
            Action::DeveloperMode(on) => {
                if self.state.preview
                    || self.state.discord_user.is_none()
                    || self.state.discord_developer_mode == Some(on)
                {
                    return vec![];
                }
                self.state.discord_developer_mode = Some(on);
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::DeveloperMode(on),
                ))]
            }
            Action::ChangePrivacy(change) => self.change_privacy(change),
            Action::SoundboardVolume(slider) => {
                let volume = selixyyap_model::volume::from_slider(slider.clamp(0.0, 100.0)) * 100.0;
                if self.state.preview
                    || self.state.discord_user.is_none()
                    || (self.state.soundboard_volume - volume).abs() < 0.01
                {
                    return vec![];
                }
                self.state.soundboard_volume = volume;
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::SoundboardVolume(volume),
                ))]
            }
            Action::AfkTimeout(seconds) => {
                if self.state.preview
                    || self.state.discord_user.is_none()
                    || self.state.discord_afk_timeout == seconds
                {
                    return vec![];
                }
                self.state.discord_afk_timeout = seconds;
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::AfkTimeout(seconds),
                ))]
            }
            #[cfg(feature = "discord")]
            Action::SetClientTheme { standard, client } => self.set_client_theme(standard, client),
            #[cfg(feature = "discord")]
            Action::ShowClientTheme(shown) => {
                self.state.client_theme_shown = shown;
                vec![]
            }
            Action::LoadSoundCatalog => {
                if self.state.preview || self.state.discord_user.is_none() {
                    return vec![];
                }
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::SoundCatalog,
                ))]
            }
            Action::SetJoinSound { server, sound } => {
                if self.state.preview || self.state.discord_user.is_none() {
                    return vec![];
                }
                let sound = match sound {
                    None => None,
                    Some(id) => {
                        let found = self
                            .state
                            .sound_catalog
                            .iter()
                            .flat_map(|groups| groups.iter())
                            .flat_map(|group| &group.sounds)
                            .find(|sound| sound.id == id);
                        let Some(found) = found else { return vec![] };
                        Some((id, found.guild.clone()))
                    }
                };
                self.state.join_sounds.retain(|join| join.server != server);
                if let Some((id, guild)) = &sound {
                    self.state.join_sounds.push(JoinSound {
                        server: server.clone(),
                        sound: id.clone(),
                        guild: guild.clone(),
                    });
                }
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::SetJoinSound { server, sound },
                ))]
            }
            Action::Inactive { since, show_idle } => {
                let signed_out = self.state.account.is_none() && !self.state.busy;
                if self.state.preview || signed_out {
                    return vec![];
                }
                let mut effects = self.feed_quiet_since(since);
                effects.push(Effect::Backend(Command::Discord(
                    DiscordCommand::Inactive { since, show_idle },
                )));
                effects
            }
            Action::ConfirmVoiceSwitch => self.confirm_voice_switch(),
            Action::CancelVoiceSwitch => {
                self.state.switch_voice = None;
                self.state.pending_watch = None;
                self.state.pending_camera = None;
                vec![]
            }
            Action::ShowVoicePerson { room, user } => self.show_voice_person(room, user),
            Action::DismissVoiceError => {
                self.state.voice.error = None;
                vec![]
            }
            Action::ReplyPing(ping) => {
                self.state.reply_ping = ping;
                vec![]
            }
            Action::ToggleReplyPing { aside } => {
                let room = if aside {
                    self.state.aside.as_ref().map(|aside| &aside.room)
                } else {
                    self.state.selected.as_ref()
                };
                if let Some(room) = room.cloned()
                    && let Some(Compose::Reply { ping, .. }) = self.state.compose.get_mut(&room)
                {
                    *ping = !*ping;
                }
                vec![]
            }
            Action::StripTracking(strip) => {
                self.state.strip_tracking = strip;
                vec![]
            }
            Action::HideNameplates(hide) => {
                self.state.hide_nameplates = hide;
                vec![]
            }
            Action::OpenProfileTab(tab) => self.open_profile_tab(tab),
            Action::LoadOwnProfile => self.load_own_profile(),
            Action::OpenWishlist => self.open_wishlist(),
            Action::ChooseServerTag(server) => {
                self.choose_server_tag(server);
                vec![]
            }
            Action::ChooseNameStyle {
                font,
                effect,
                colours,
            } => {
                self.choose_name_style(font, effect, &colours);
                vec![]
            }
            Action::SetCosmetics(cosmetics) => {
                self.state.cosmetics = cosmetics;
                vec![]
            }
            Action::WindowFocused(focused) => self.window_focused(focused),
            Action::ActivityCardsHidden(hidden) => self.set_activity_cards_hidden(hidden),
            Action::ActivityAbout(open) => {
                self.state.activity_about = open;
                vec![]
            }
            Action::ShowUserSettingsPage(page) => self.show_user_settings_page(page),
            Action::SkipCallPrompt(skip) => {
                self.state.skip_call_prompt = skip;
                vec![]
            }
            Action::HideBlocked(hide) => {
                if self.state.hide_blocked == hide {
                    return vec![];
                }
                self.state.hide_blocked = hide;
                let all = match self.with_blocked.take() {
                    Some((all, shown)) if Arc::ptr_eq(&shown, &self.state.messages) => all,
                    _ => self.state.messages.clone(),
                };
                self.state.messages = self.without_blocked(all);
                vec![]
            }
            Action::ShowHiddenChannels(shown) => {
                if self.state.show_hidden_channels == shown {
                    return vec![];
                }
                self.state.show_hidden_channels = shown;
                self.list_discord()
            }
            Action::SyncDiscordReads(sync) => {
                self.state.sync_discord_reads = sync;
                vec![]
            }
            Action::ShowProfile { user, large } => self.show_profile(user, large),
            Action::ShowDmProfile(id) => self.show_dm_profile(id),
            Action::OpenAccountCard => self.open_account_card(),
            Action::PreviewServer(server) => self.preview_server(server),
            Action::OpenServerTag(server) => self.open_server_tag(server),
            Action::ShowFriendProfile { user, large } => self.show_friend_profile(user, large),
            Action::EnlargeProfile => {
                if let Some(view) = self.state.profile.as_mut().filter(|view| !view.large) {
                    Arc::make_mut(view).large = true;
                }
                vec![]
            }
            Action::CloseProfile => {
                if self.state.profile.as_ref().is_some_and(|view| view.account) {
                    self.account_card_closed = Some(std::time::Instant::now());
                }
                self.state.profile = None;
                vec![]
            }
            Action::ShowRole(role) => self.show_role(role),
            Action::CloseRole => {
                self.state.role = None;
                vec![]
            }
            Action::AnswerRequest(accept) => self.answer_request(accept),
            Action::Voice(voice::Command::Join(id)) => self.dispatch(Action::RequestJoinVoice(id)),
            Action::Voice(command) => self.voice_command(command),
            Action::UnmuteOnJoin => self.voice_command_quietly(voice::Command::Mute(false)),
            Action::DeafenOnJoin => self.voice_command_quietly(voice::Command::Deafen(true)),
        }
    }

    fn without_blocked(&mut self, messages: TimelineArc) -> TimelineArc {
        if !self.state.hide_blocked || !messages.iter().any(|message| message.blocked) {
            self.with_blocked = None;
            return messages;
        }
        let shown: TimelineArc = Arc::new(
            messages
                .iter()
                .filter(|message| !message.blocked)
                .cloned()
                .collect(),
        );
        self.with_blocked = Some((messages, shown.clone()));
        shown
    }

    fn alert(&self, notification: chat::Notification) -> chat::Alert {
        let chat::Notification {
            room,
            author,
            body,
            avatar,
            mention,
        } = notification;
        let place = self.state.rooms.iter().find(|known| known.id == room);
        let server = self
            .state
            .servers
            .iter()
            .find(|server| server.channels.contains(&room));
        let title = match (place, server) {
            (Some(place), _) if place.direct && place.person.is_some() => author,
            (Some(place), Some(server)) if server.discord => {
                format!("{author} (#{}, {})", place.name, server.name)
            }
            (Some(place), _) => format!("{author} ({})", place.name),
            (None, _) => author,
        };
        let picture = avatar.and_then(|avatar| self.state.pictures.get(&avatar).cloned());
        chat::Alert {
            room,
            title,
            body,
            picture,
            call: false,
            mention,
        }
    }

    fn apply_event(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::InteractionModal(modal) => self.open_interaction_modal(modal),
            Event::InteractionFailed { nonce, reason } => {
                self.interaction_answered(&nonce, Some(reason), false);
            }
            Event::InteractionSucceeded(nonce) => self.interaction_answered(&nonce, None, false),
            Event::InteractionSettled(nonce) => self.interaction_answered(&nonce, None, true),
            Event::InteractionCreated { .. }
            | Event::CommandIndex { .. }
            | Event::CommandIndexChanged { .. }
            | Event::AutocompleteChoices { .. } => return self.command_event(event),
            Event::Voice(state) => {
                let sounds = call_sounds(&self.state.voice, &state);
                if let (Some(from), Some(to)) = (&self.state.voice.room, &state.room)
                    && from != to
                    && self.state.voice.active()
                    && self.state.selected.as_ref() == Some(from)
                {
                    self.pending_open = Some(to.clone());
                }
                if let Some((room, _)) = &self.state.pending_watch
                    && self.state.voice.room.as_ref() == Some(room)
                    && state.room.as_ref() != Some(room)
                {
                    self.state.pending_watch = None;
                }
                if let Some(room) = &self.state.pending_camera
                    && self.state.voice.room.as_ref() == Some(room)
                    && state.room.as_ref() != Some(room)
                {
                    self.state.pending_camera = None;
                }
                self.state.voice = state;
                let mut effects = sounds;
                effects.extend(self.watch_when_connected());
                effects.extend(self.film_when_connected());
                return effects;
            }
            Event::Connected {
                user,
                trusted,
                storage,
            } => {
                self.state.account = Some(user);
                self.state.trusted = trusted;
                self.state.storage = Some(storage);
                self.state.busy = false;
                self.state.notice = None;
            }
            Event::Bridge(event) => return self.bridge_event(event),
            Event::Rooms(index) => {
                chat::share_list(&mut self.matrix_rooms, index.rooms);
                chat::share_list(&mut self.matrix_servers, index.servers);
                return self.show_lists();
            }
            Event::Image {
                room,
                item,
                index,
                picture,
            } => {
                if self.state.room_of(&item) == Some(&room)
                    && let Some(viewer) = &mut self.state.viewer
                    && viewer.item == item
                {
                    viewer.pictures.insert(index, Some(picture));
                }
            }
            Event::Picture { url, picture } => self.keep_picture(url, picture),
            Event::Video(video) => {
                self.state.video = video.filter(|video| self.state.shows_room(&video.room));
            }
            Event::VoiceMessage(playback) => {
                self.state.voice_message =
                    playback.filter(|playback| self.state.shows_room(&playback.room));
            }
            Event::Notify(_) if self.state.do_not_disturb() => {}
            Event::Notify(notification) if self.group_silences(&notification) => {}
            Event::Notify(notification) => return vec![Effect::Notify(self.alert(notification))],
            Event::Typing { room, names } => {
                if names.is_empty() {
                    self.state.typing.remove(&room);
                } else {
                    self.state.typing.insert(room, names);
                }
            }
            #[cfg(feature = "discord")]
            Event::Discord(snapshot) => return self.show_snapshot(snapshot),
            Event::Timeline { room, messages }
                if self
                    .state
                    .aside
                    .as_ref()
                    .is_some_and(|aside| aside.room == room) =>
            {
                return self.aside_timeline(messages);
            }
            Event::Timeline { room, messages } => {
                if self.state.selected.as_ref() == Some(&room) && !self.focusing {
                    if let Some(first) = self.state.messages.first()
                        && !messages.iter().any(|message| message.item == first.item)
                    {
                        self.state.history_start = false;
                    }
                    self.state.room_ready = true;
                    let messages = self.own_face(&room, messages);
                    self.state.messages = self.without_blocked(Arc::new(messages));
                    self.show_sent_commands();
                    let mut effects = self.place_unread();
                    effects.extend(self.seek());
                    effects.extend(self.read_latest());
                    return effects;
                }
            }
            Event::RoomError { room, message } => {
                if self.state.selected.as_ref() == Some(&room)
                    || self
                        .state
                        .aside
                        .as_ref()
                        .is_some_and(|aside| aside.room == room)
                {
                    self.state.notice = Some(message);
                }
            }
            Event::VoteRefused { reason } => {
                self.state.vote_refused = Some(VoteRefusal { reason });
            }
            Event::Profile { user, result } => return self.show_fetched_profile(user, result),
            Event::ActivityFeed(entries) => return self.show_activity_feed(entries),
            Event::ActivityFeedDue => return self.activity_feed_due(),
            Event::ActivityPeople { room, people } => self.show_activity_people(room, people),
            Event::KeptProfile { user, profile } => return self.show_kept_profile(user, profile),
            Event::Wishlist { id, wishlist } => self.wishlist_loaded(&id, wishlist),
            Event::ProfileBoard { user, widgets } => self.profile_board_named(&user, widgets),
            Event::ProfileRecent { user, recent } => self.profile_recent_came(&user, recent),
            Event::BadgeLevels { user, badges } => self.show_badge_levels(&user, badges),
            Event::ProfileFrame { user, frame } => self.show_profile_frame(&user, &frame),
            Event::ProfileTheme { user, theme } => self.show_profile_theme(&user, theme),
            Event::ProfileEffect(effect) => {
                let profile_effects = &mut self.state.profile_effects;
                profile_effects.retain(|kept| kept.sku != effect.sku);
                profile_effects.push(effect);
                if profile_effects.len() > 8 {
                    profile_effects.remove(0);
                }
            }
            Event::Members { room, members } => {
                let listed = members.is_err() && matches!(self.state.members, Some(Ok(_)));
                if self.state.selected.as_ref() == Some(&room) && !listed {
                    self.state.members = Some(members.map(Arc::new));
                }
            }
            Event::People {
                query,
                discord,
                people,
            } => {
                if let Some(new_dm) = &mut self.state.new_dm
                    && new_dm.query.trim() == query.trim()
                {
                    if discord {
                        new_dm.discord = people;
                    } else {
                        new_dm.matrix = people;
                    }
                }
            }
            Event::DmStarted(Ok(room)) => {
                if self.state.new_dm.is_some() || std::mem::take(&mut self.starting_dm) {
                    self.state.new_dm = None;
                    self.pending_open = Some(room);
                }
            }
            Event::ThreadOpened { room, result } => self.thread_opened(room, result),
            Event::Pins { room, result } => self.pins_came(room, result),
            Event::GifCategories(result) => self.gif_categories_came(result),
            Event::Gifs { query, result } => self.gifs_came(query, result),
            Event::GifSuggestions { query, terms } => self.gif_suggestions_came(query, terms),
            Event::FavoriteGifs(result) => return self.favorite_gifs_came(result),
            Event::KeptFavoriteGifs(favorites) => self.kept_favorite_gifs_came(favorites),
            Event::PlacesUsed(result) => self.state.places_used.came(result),
            Event::DiscordEmojis(emojis) => {
                let (known, now) = (&mut self.state.discord_emojis, selixyyap_i18n::clock::now_ms());
                if let Some(favorites) = emojis.favorites {
                    known.favorites = favorites;
                }
                if let Some(used) = emojis.used {
                    known.frequent = place_search::rank_emojis(used, now);
                }
                if let Some(reactions) = emojis.reactions {
                    known.reactions = place_search::rank_emojis(reactions, now);
                }
            }
            Event::GifPicture { url, picture } => self.gif_picture_came(url, picture),
            Event::StickerPacks(result) => return self.sticker_packs_came(result),
            Event::KeptStickerPacks(packs) => return self.kept_sticker_packs_came(packs),
            Event::StickerPicture { url, picture } => self.sticker_picture_came(url, picture),
            Event::StickerSent { room, result } => self.sticker_sent(room, result),
            Event::Reactors {
                item,
                key,
                after,
                limit,
                result,
                ..
            } => self.reactors_came(item, key, after, limit, result),
            Event::Threads {
                room,
                query,
                offset,
                result,
                starters,
            } => return self.threads_came(room, query, offset, result, starters),
            Event::Posts { room, result } => return self.posts_came(room, result),
            Event::ThreadStarted { room, result } => return self.thread_started(room, result),
            Event::ForumPosted { room, result } => return self.forum_posted(room, result),
            Event::EventCreated { result } => return self.event_created(result),
            Event::Found {
                place,
                query,
                offset,
                result,
            } => self.found(place, query, offset, result),
            Event::Mentions { result } => self.mentions_came(result),
            Event::Topic { room, topic } => {
                if self.state.selected.as_ref() == Some(&room) {
                    self.state.topic = topic;
                }
            }
            Event::GroupChanged(result) => self.group_changed(result),
            Event::InviteMade { room, result } => {
                let made = result.is_ok();
                self.invite_made(room.clone(), result);
                if made {
                    return self.invites_after(&room);
                }
            }
            Event::InviteSent { result, .. } => self.invite_sent(result),
            Event::InviteResolved { code, result } => return self.invite_resolved(code, result),
            Event::JoinCaptcha { code, page } => return self.join_captcha(code, page),
            Event::ServerJoined { code, result } => return self.server_joined(code, result),
            Event::ServerCreated(result) => return self.server_created(result),
            Event::OAuthResolved { query, result } => return self.oauth_resolved(query, result),
            Event::OAuthAuthorized { query, result } => {
                return self.oauth_authorized(query, result);
            }
            Event::EventResolved { event, result } => return self.event_resolved(event, result),
            Event::EventInterestSet {
                event,
                interested,
                result,
            } => return self.event_interest_set(event, interested, result),
            Event::GiftResolved { code, result } => return self.gift_resolved(code, result),
            Event::GiftRedeemed { code, result } => return self.gift_redeemed(code, result),
            Event::ChannelLoaded { room, result } => self.channel_settings_loaded(&room, result),
            Event::ChannelSaved(result) => {
                if !self.channel_settings_saved(&result) {
                    self.channel_saved(result);
                }
            }
            Event::OverwritesChanged { room, result } => self.overwrites_changed(room, result),
            Event::OverwriteNames { room, members } => self.overwrite_names(room, members),
            Event::Left { place, result } => self.left(place, result),
            Event::ServerDeleted { server, result } => self.server_deleted(server, result),
            Event::ServerTransferred { server, result } => self.server_transferred(server, result),
            Event::ServerPincodeSent { server, result } => self.server_pincode_sent(server, result),
            Event::OwnProfile { server, result } => return self.own_profile_loaded(server, result),
            Event::ProfilePicture { kind, path, result } => {
                self.profile_picture_read(kind, path, result);
            }
            Event::ProfileSaved { server, result } => return self.profile_saved(server, result),
            Event::MfaRequired { id, methods } => return self.mfa_required(id, methods),
            Event::MfaFinished { id, result } => return self.mfa_finished(id, result),
            Event::MfaTexted { id, result } => self.mfa_texted(id, result),
            Event::ServerSettingsLoaded {
                server,
                section,
                result,
            } => self.server_settings_loaded(server, section, result),
            Event::ServerPicture { kind, path, result } => {
                self.server_picture_read(kind, path, result);
            }
            Event::ServerSettingsChanged { server, settings } => {
                self.server_settings_changed(server, *settings);
            }
            Event::ServerSettingsSaved { server, result } => {
                self.server_settings_saved(server, result);
            }
            Event::ServerRoleChanged { server, role } => {
                self.server_role_changed(server, Some(*role), None);
            }
            Event::ServerRoleDeleted { server, role } => {
                self.server_role_changed(server, None, Some(role));
            }
            Event::BansLoaded {
                server,
                searched,
                result,
            } => self.bans_loaded(server, searched, result),
            Event::Unbanned {
                server,
                user,
                result,
            } => self.unbanned(server, user, result),
            Event::BoostOfferLoaded(result) => self.boost_offer_loaded(result),
            Event::GiftOfferLoaded(result) => self.gift_offer_loaded(result),
            Event::AuditLogLoaded {
                server,
                query,
                result,
            } => self.audit_log_loaded(server, query, result),
            Event::MembersFound {
                server,
                query,
                result,
            } => return self.members_found(server, query, result),
            Event::MembersIndexing { server, query } => self.members_indexing(server, query),
            Event::InvitesLoaded { server, result } => self.invites_loaded(server, result),
            Event::InviteRevoked {
                server,
                code,
                result,
            } => self.invite_revoked(server, code, result),
            Event::ServerPaused { server, result } => self.server_paused(server, result),
            Event::ServerPreview { server, result } => self.show_server_preview(server, result),
            Event::TagServer { server, result } => self.show_tag_server(server, result),
            Event::EmojisChanged {
                server,
                upload,
                result,
                emojis,
            } => self.emojis_changed(server, upload, result, emojis),
            Event::StickersChanged {
                server,
                form,
                result,
                stickers,
            } => self.stickers_changed(server, form, result, stickers),
            Event::ServerStickers { server, stickers } => self.server_stickers(server, stickers),
            Event::ServerBan {
                server,
                ban,
                banned,
            } => self.server_ban(server, *ban, banned),
            Event::RoleHolders {
                server,
                role,
                result,
                count,
            } => self.role_holders(server, role, result, count),
            Event::RoleCandidates {
                server,
                query,
                members,
            } => {
                if !self.overwrite_candidates(&server, &query, &members) {
                    self.role_candidates(server, query, members);
                }
            }
            Event::FriendAdded(outcome) => {
                if let Some(dialog) = &mut self.state.add_friend {
                    dialog.sending = false;
                    dialog.outcome = Some(outcome);
                }
            }
            Event::DiscordUnlinked => return self.forget_discord(),
            Event::DiscordSwitched => {
                let effects = self.forget_discord();
                self.state.discord_linked = true;
                self.state.account_name = None;
                self.state.account_avatar = None;
                self.state.account_username = None;
                return effects;
            }
            Event::DiscordAccounts { accounts, active } => {
                self.state.discord_accounts = accounts;
                self.state.discord_active = active;
                return self.name_account();
            }
            Event::DiscordAccountChecked { id, valid } => self.account_checked(id, valid),
            Event::Note { user, result } => {
                if let Ok(note) = &result {
                    for view in [&mut self.state.profile, &mut self.state.panel_profile]
                        .into_iter()
                        .flatten()
                        .filter(|view| view.profile.id == user && view.profile.note != *note)
                        .map(Arc::make_mut)
                    {
                        view.profile.note.clone_from(note);
                    }
                }
                if let Some(dialog) = self
                    .state
                    .person_dialog
                    .as_mut()
                    .filter(|dialog| dialog.user == user && dialog.ask == PersonAsk::Note)
                {
                    match result {
                        Ok(note) => dialog.text = Some(note),
                        Err(error) => {
                            dialog.text = Some(String::new());
                            dialog.error = Some(format!("Couldn't load your note: {error}"));
                        }
                    }
                }
            }
            Event::PersonSaved(result) => {
                if let Some(dialog) = &mut self.state.person_dialog {
                    match result {
                        Ok(()) => {
                            self.state.person_dialog = None;
                            return self.members_again();
                        }
                        Err(error) => {
                            dialog.saving = false;
                            dialog.error = Some(error);
                        }
                    }
                }
            }
            Event::CustomStatusSet(Ok(())) => {
                self.state.status_editor = None;
            }
            Event::StatusSet(result) => {
                if let Err(error) = result {
                    self.state.notice = Some(crate::notice::said("notice.couldn_t_change_your_status", &[&error]));
                }
            }
            Event::SoundboardVolumeSet(Err(error)) => {
                self.state.notice = Some(crate::notice::said("notice.couldn_t_change_the_soundboard_volume", &[&error]));
            }
            Event::AfkTimeoutSet(Err(error)) => {
                self.state.notice = Some(crate::notice::said(
                    "notice.couldn_t_change_the_mobile_notification_delay",
                    &[&error],
                ));
            }
            Event::AfkTimeoutSet(Ok(())) => {}
            Event::JoinSoundSet(Err(error)) => {
                self.state.notice = Some(crate::notice::said("notice.couldn_t_change_your_entrance_sound", &[&error]));
            }
            Event::ClientThemeSet(Err(error)) => {
                #[cfg(feature = "discord")]
                {
                    self.state.client_theme_shown = None;
                    self.state.discord_standard_pending = None;
                }
                self.state.notice = Some(crate::notice::said("notice.couldn_t_change_your_theme", &[&error]));
            }
            Event::ClientThemeSet(Ok(())) => {}
            Event::SoundboardVolumeSet(Ok(())) | Event::JoinSoundSet(Ok(())) => {}
            Event::SoundCatalog(result) => match result {
                Ok(groups) => {
                    let pictures = groups
                        .iter()
                        .flat_map(|group| &group.sounds)
                        .filter_map(|sound| sound.picture.clone())
                        .collect();
                    self.state.sound_catalog = Some(groups);
                    return self.load_pictures(pictures);
                }
                Err(error) => {
                    self.state.notice =
                        Some(format!("Couldn't list the soundboard's sounds: {error}"));
                }
            },
            Event::StreamPreviewsSet(result) => {
                if let Err(error) = result {
                    self.state.stream_previews_disabled = !self.state.stream_previews_disabled;
                    self.state.notice =
                        Some(crate::notice::said("notice.couldn_t_change_your_stream_previews", &[&error]));
                }
            }
            Event::PrivacySet(result) => self.privacy_set(result),
            Event::ShowGameSet(result) => {
                if let Err(error) = result {
                    self.state.discord_show_game = !self.state.discord_show_game;
                    self.state.notice = Some(crate::notice::said(
                        "notice.couldn_t_change_sharing_the_game_you_play",
                        &[&error],
                    ));
                }
            }
            Event::DisplaySet(result) => {
                if let Err(error) = result {
                    self.state.discord_display = self.state.discord_display_sent;
                    self.state.notice =
                        Some(crate::notice::said("notice.couldn_t_change_this_setting_on_your_account", &[&error]));
                }
            }
            Event::DevicesCounted(count) => {
                self.state.account_devices = Some(count);
            }
            Event::EmailsRead(categories) => {
                self.state.account_emails = categories;
            }
            Event::StandingRead(state) => {
                self.state.account_standing = Some(state);
            }
            Event::DeveloperModeSet(result) => {
                if let Err(error) = result {
                    self.state.discord_developer_mode =
                        self.state.discord_developer_mode.map(|on| !on);
                    self.state.notice = Some(crate::notice::said("notice.couldn_t_change_developer_mode", &[&error]));
                }
            }
            Event::CustomStatusSet(Err(error)) => {
                if let Some(editor) = &mut self.state.status_editor {
                    editor.saving = false;
                    editor.error = Some(error);
                }
            }
            Event::DmStarted(Err(error)) => {
                if let Some(new_dm) = &mut self.state.new_dm {
                    new_dm.starting = false;
                    new_dm.error = Some(error);
                } else if std::mem::take(&mut self.starting_dm) {
                    self.pending_call = false;
                    self.pending_message = None;
                    self.state.notice = Some(error);
                }
            }
            Event::RoleMembers {
                room,
                role,
                name,
                color,
                members,
            } => {
                if self.state.selected.as_ref() == Some(&room)
                    && let Some(view) = self.state.role.as_mut().filter(|view| view.id == role)
                {
                    view.name = name;
                    view.color = color;
                    view.members = Some(members);
                }
            }
            Event::MentionGroups { room, groups } => {
                if self.state.selected.as_ref() == Some(&room) {
                    self.state.mention_groups = groups;
                }
            }
            Event::MemberMatches {
                room,
                query,
                members,
            } => {
                self.select_member_matches(&room, &query, &members);
                if self.state.selected.as_ref() == Some(&room) {
                    for member in members {
                        if !self
                            .state
                            .found_members
                            .iter()
                            .any(|known| known.id == member.id)
                        {
                            self.state.found_members.push(member);
                        }
                    }
                }
            }
            Event::HistoryLoaded {
                room,
                direction,
                history,
            } => {
                if self
                    .state
                    .aside
                    .as_ref()
                    .is_some_and(|aside| aside.room == room)
                {
                    self.aside_history(direction, history);
                } else if self.state.selected.as_ref() == Some(&room) {
                    return self.history_loaded(direction, history);
                }
            }
            Event::HistoryUnavailable { room } => {
                if self.state.selected.as_ref() == Some(&room) {
                    self.state.history_unavailable = true;
                }
            }
            Event::SendResult { room, body, result } => {
                if self.state.sending.as_ref() == Some(&room) {
                    self.state.sending = None;
                }
                let sent = self.sent_draft.take().unwrap_or(body);
                let files = std::mem::take(&mut self.sent_files);
                match result {
                    Ok(()) => {
                        if self.state.drafts.get(&room) == Some(&sent) {
                            self.state.drafts.remove(&room);
                        }
                        if let Some(staged) = self.state.staged.get_mut(&room) {
                            staged.retain(|file| !files.contains(&file.path));
                        }
                        if matches!(self.state.compose.get(&room), Some(Compose::Reply { .. })) {
                            self.state.compose.remove(&room);
                        }
                        self.state.notice = None;
                    }
                    Err(error) => self.state.notice = Some(error.into()),
                }
            }
            Event::EditResult { room, item, result } => {
                if self.state.sending.as_ref() == Some(&room) {
                    self.state.sending = None;
                }
                match result {
                    Ok(()) => {
                        if self
                            .state
                            .edit
                            .as_ref()
                            .is_some_and(|edit| edit.room == room && edit.item == item)
                        {
                            self.state.edit = None;
                        }
                        self.state.notice = None;
                    }
                    Err(error) => self.state.notice = Some(error),
                }
            }
            Event::Forwarded { room, result } => self.forwarded(room, result),
            Event::PollPosted { room, result } => self.poll_posted(room, result),
            Event::Draft { room, body } => {
                if self.state.drafts.get(&room).is_none_or(String::is_empty)
                    && !self.state.compose.contains_key(&room)
                {
                    self.state.drafts.insert(room, body);
                }
            }
            Event::Saved { room, name, result } => {
                if self.state.selected.as_ref() == Some(&room) {
                    match result {
                        Ok(()) => {
                            self.state.toast = Some(crate::notice::said("notice.saved", &[&name]));
                        }
                        Err(error) => self.state.notice = Some(error.into()),
                    }
                }
            }
            Event::Copied(picture) => match picture {
                Ok(picture) => return vec![Effect::CopyPicture(picture)],
                Err(error) => self.state.notice = Some(error.into()),
            },
            Event::Sync(online) => self.state.online = online,
            Event::Error(error) => {
                self.state.busy = false;
                self.state.notice = Some(error);
            }
            Event::LoggedOut => self.reset(),
        }
        vec![]
    }

    fn start(&mut self, start: chat::Start) -> Vec<Effect> {
        self.state.busy = true;
        self.state.notice = Some(crate::notice::said("notice.connecting_to_discord", &[]));
        vec![Effect::Start(start)]
    }

    pub fn discord_gradient(&self) -> Option<selixyyap_theme::gradient::Gradient> {
        #[cfg(feature = "discord")]
        if let Some(shown) = &self.state.client_theme_shown {
            return shown.as_ref().and_then(selixyyap_theme::gradient::of);
        }
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            return snapshot
                .account
                .as_ref()
                .and_then(|account| account.client_theme.as_ref())
                .and_then(selixyyap_theme::gradient::of);
        }
        None
    }

    pub fn discord_nitro(&self) -> bool {
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            return snapshot
                .account
                .as_ref()
                .is_some_and(|account| account.premium_type > 0);
        }
        false
    }

    pub fn emoji_server(&self, id: &str) -> Option<String> {
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            return snapshot
                .servers
                .iter()
                .find(|server| server.emojis.iter().any(|emoji| emoji.id == id))
                .map(|server| discord::server_id(&server.id));
        }
        #[cfg(not(feature = "discord"))]
        let _ = id;
        None
    }

    pub fn emoji_sets(&self) -> Vec<chat::EmojiSet> {
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            let here = self
                .state
                .selected
                .as_deref()
                .and_then(discord::parse_room)
                .map(|(guild, _)| guild);
            let nitro = snapshot
                .account
                .as_ref()
                .is_some_and(|account| account.premium_type > 0);
            let external = nitro && self.may_use_external(chat::Permission::UseExternalEmojis);
            let mut servers: Vec<_> = snapshot.servers.iter().collect();
            servers.sort_by_key(|server| Some(server.id.as_str()) != here);
            return servers
                .into_iter()
                .map(|server| {
                    let ours = Some(server.id.as_str()) == here;
                    chat::EmojiSet {
                        id: server.id.clone(),
                        server: server.name.clone(),
                        icon: server.icon.clone(),
                        emoji: server
                            .emojis
                            .iter()
                            .filter(|emoji| emoji.available)
                            .map(|emoji| chat::CustomEmoji {
                                text: format!(":{}:", emoji.name),
                                id: emoji.id.clone(),
                                animated: emoji.animated,
                                usable: if ours {
                                    nitro || !emoji.animated
                                } else {
                                    external
                                },
                                picture: selixyyap_discord::ready::custom_emoji(
                                    &emoji.id,
                                    emoji.animated,
                                    chat::EMOJI_PICTURE_SIZE,
                                ),
                            })
                            .collect(),
                    }
                })
                .filter(|set| !set.emoji.is_empty())
                .collect();
        }
        vec![]
    }

    pub fn visible_message_emoji(&self) -> impl Iterator<Item = &chat::CustomEmoji> {
        fn shown<'a>(messages: &'a [Arc<ChatMessage>], ids: &[String]) -> &'a [Arc<ChatMessage>] {
            visible_range(messages, ids).map_or(&[], |range| &messages[range])
        }
        let timeline = shown(&self.state.messages, &self.visible_messages);
        let aside = self
            .state
            .aside
            .as_ref()
            .map_or(&[][..], |aside| shown(&aside.messages, &self.aside_visible));
        timeline
            .iter()
            .chain(aside)
            .flat_map(|message| &message.emoji)
    }

    pub fn emoji_by_id(&self, ids: &HashSet<&str>) -> Vec<chat::CustomEmoji> {
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            if ids.is_empty() {
                return Vec::new();
            }
            let here = self
                .state
                .selected
                .as_deref()
                .and_then(discord::parse_room)
                .map(|(guild, _)| guild);
            let nitro = snapshot
                .account
                .as_ref()
                .is_some_and(|account| account.premium_type > 0);
            return snapshot
                .servers
                .iter()
                .flat_map(|server| {
                    let ours = Some(server.id.as_str()) == here;
                    server
                        .emojis
                        .iter()
                        .filter(|emoji| emoji.available && ids.contains(emoji.id.as_str()))
                        .map(move |emoji| (emoji, nitro || (ours && !emoji.animated)))
                })
                .map(|(emoji, usable)| chat::CustomEmoji {
                    text: format!(":{}:", emoji.name),
                    id: emoji.id.clone(),
                    animated: emoji.animated,
                    usable,
                    picture: selixyyap_discord::ready::custom_emoji(
                        &emoji.id,
                        emoji.animated,
                        chat::EMOJI_PICTURE_SIZE,
                    ),
                })
                .collect();
        }
        #[cfg(not(feature = "discord"))]
        let _ = ids;
        Vec::new()
    }

    pub fn usable_emoji(&self) -> Vec<chat::EmojiSet> {
        self.emoji_sets()
            .into_iter()
            .map(|set| chat::EmojiSet {
                emoji: set.emoji.into_iter().filter(|emoji| emoji.usable).collect(),
                ..set
            })
            .filter(|set| !set.emoji.is_empty())
            .collect()
    }

    pub fn frequent_reactions(&self, count: usize) -> Vec<String> {
        let mut used: Vec<_> = self.reaction_uses.iter().collect();
        used.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        let mut frequent: Vec<String> = Vec::with_capacity(count);
        for key in used
            .into_iter()
            .map(|(key, _)| key.as_str())
            .chain(DEFAULT_REACTIONS)
        {
            if frequent.len() == count {
                break;
            }
            if !frequent.iter().any(|known| known == key) {
                frequent.push(key.to_owned());
            }
        }
        frequent
    }

    fn wanted_pictures(&self, urls: Vec<String>) -> Vec<Effect> {
        let urls: Vec<String> = urls
            .into_iter()
            .filter(|url| !url.is_empty() && !self.state.pictures.contains_key(url))
            .collect();
        if urls.is_empty() {
            return vec![];
        }
        rooms::picture_effects(urls)
    }

    #[cfg(feature = "discord")]
    pub(crate) fn favorite_emoji(&mut self, name: String) -> Vec<Effect> {
        if name.is_empty() || self.state.preview {
            return vec![];
        }
        let favorites = &mut self.state.discord_emojis.favorites;
        match favorites.iter().position(|known| *known == name) {
            Some(index) => {
                favorites.remove(index);
            }
            None if favorites.len() >= selixyyap_discord::frecency::MOST_FAVORITE_EMOJIS => {
                self.state.notice = Some(crate::notice::said(
                    "notice.you_can_have_up_to_favourite_emoji",
                    &[&selixyyap_discord::frecency::MOST_FAVORITE_EMOJIS],
                ));
                return vec![];
            }
            None => favorites.push(name),
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::SetFavoriteEmojis(favorites.clone()),
        ))]
    }

    #[cfg(not(feature = "discord"))]
    #[cfg_attr(
        not(feature = "discord"),
        allow(
            clippy::needless_pass_by_ref_mut,
            reason = "builds with Discord change it"
        )
    )]
    pub(crate) fn favorite_emoji(&mut self, _name: String) -> Vec<Effect> {
        vec![]
    }

    pub fn reaction_uses(&self) -> &HashMap<String, u32> {
        &self.reaction_uses
    }

    pub fn remember_reaction_uses(&mut self, uses: HashMap<String, u32>) {
        for (key, count) in uses {
            let known = self.reaction_uses.entry(key).or_default();
            *known = (*known).max(count);
        }
    }

    fn remember_view(&mut self) {
        let Some(room) = self.state.selected.clone() else {
            return;
        };
        if !self.state.shows_text()
            || !self.state.room_ready
            || self.state.preview
            || Network::of(&room) != Network::Discord
        {
            return;
        }
        self.shown.retain(|shown| shown.room != room);
        if self.state.detached || self.focusing {
            return;
        }
        self.shown.push(Shown {
            room,
            messages: Arc::new(shelved(&self.state.messages)),
            members: self.state.members.clone(),
        });
        if self.shown.len() > SHOWN {
            self.shown.remove(0);
        }
    }

    pub fn last_channels(&self) -> HashMap<String, String> {
        self.last_selected
            .iter()
            .map(|(navigation, room)| match navigation {
                Navigation::Server(server) => (server.clone(), room.clone()),
                Navigation::DirectMessages => (DMS_KEY.to_owned(), room.clone()),
            })
            .collect()
    }

    pub fn remember_channels(&mut self, channels: HashMap<String, String>) {
        for (server, room) in channels {
            let navigation = if server == DMS_KEY {
                Navigation::DirectMessages
            } else {
                Navigation::Server(server)
            };
            self.last_selected.entry(navigation).or_insert(room);
        }
        if !self.state.preview {
            self.state.navigation = Navigation::DirectMessages;
            self.state.dm_screen = Some(DmScreen::Contacts);
            self.state.selected = None;
        }
    }
}

pub const DMS_KEY: &str = "@me";

#[cfg(test)]
mod tests;
