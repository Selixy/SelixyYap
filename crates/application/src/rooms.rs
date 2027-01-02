use super::*;
use selixyyap_model::chat::Muting;

pub(super) fn picture_effects(urls: Vec<String>) -> Vec<Effect> {
    let (files, links): (Vec<String>, Vec<String>) =
        urls.into_iter().partition(|url| url.starts_with("file:"));
    let mut effects = Vec::new();
    if !files.is_empty() {
        effects.push(Effect::Backend(Command::Bridge(
            selixyyap_model::bridges::BridgeCommand::Pictures(files),
        )));
    }
    if !links.is_empty() {
        effects.push(Effect::Backend(Command::Discord(DiscordCommand::Pictures(
            links,
        ))));
    }
    effects
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuChoice {
    MarkRead,
    JoinVoice,
    OpenChat,
    Profile,
    Message,
    AddFriend,
    AcceptFriend,
    CancelFriendRequest,
    TrustMedia,
    DistrustMedia,
    Pin,
    Unpin,
    Archive,
    Unarchive,
    Call,
    AddNote,
    AddNickname,
    EditNickname,
    CloseDm,
    LeaveGroup,
    LeaveCommunity,
    InviteToServer,
    Unfriend,
    Ignore,
    Unignore,
    Block,
    Unblock,
    Mute,
    Unmute,
    Apps,
    CopyLink,
    CopyId,
    CopyChannelId,
    Mention,
    ServerNickname,
    Roles,
    Timeout,
    RemoveTimeout,
    Kick,
    Ban,
    TransferOwnership,
    LocalMute,
    SoundboardMute,
    SelfMute,
    SelfDeafen,
    MoveTo,
    ServerMute,
    ServerDeafen,
    Disconnect,
    ChannelMute,
    ChannelNotifications,
    MuteServer,
    UnmuteServer,
    ServerNotifications,
    HideMuted,
    Invite,
    PinChannel,
    UnpinChannel,
    AddToChannelList,
    RemoveFromChannelList,
    UnfollowCategory,
    ShowAllChannels,
    CreateChannel,
    CreateCategory,
    EditChannel,
    DuplicateChannel,
    DeleteChannel,
    LeaveServer,
    JoinThread,
    LeaveThread,
    EditServerProfile,
    ServerSettings,
    CreateEvent,
    ServerPrivacy,
    CollapseCategory,
    CollapseAllCategories,
    CloseAllFolders,
    MoveRailTile,
}

pub const MUTE_TIMES: [Muting; 6] = [
    Muting::Minutes(15),
    Muting::Minutes(60),
    Muting::Minutes(3 * 60),
    Muting::Minutes(8 * 60),
    Muting::Minutes(24 * 60),
    Muting::Always,
];

impl AppState {
    pub fn menu_choices(&self, id: &str) -> Vec<MenuChoice> {
        if self.servers.iter().any(|server| server.id == id) {
            self.server_choices(id)
        } else if self.is_folder(id) {
            self.folder_choices(id)
        } else if self.is_category(id) {
            self.notification_choices()
        } else {
            self.room_choices(id)
        }
    }

    pub fn is_category(&self, id: &str) -> bool {
        discord::parse_room(id).is_some_and(|(guild, _)| {
            guild != discord::DM_GUILD
                && self
                    .servers
                    .iter()
                    .any(|server| discord::parse_server(&server.id) == Some(guild))
                && !self.rooms.iter().any(|room| room.id == id)
        })
    }

    fn notification_choices(&self) -> Vec<MenuChoice> {
        if self.preview || self.discord_user.is_none() {
            return vec![];
        }
        vec![MenuChoice::ChannelMute, MenuChoice::ChannelNotifications]
    }

    pub fn person_choices(&self, user: &str) -> Vec<MenuChoice> {
        if let Some(dm) = self
            .selected_room()
            .filter(|room| room.direct && room.person.as_deref() == Some(user))
        {
            let mut choices = self.room_choices(&dm.id);
            choices.retain(|choice| !matches!(choice, MenuChoice::MarkRead | MenuChoice::CopyLink));
            return choices;
        }
        let me =
            self.discord_user.as_deref() == Some(user) || self.account.as_deref() == Some(user);
        let mut choices = vec![];
        let listed = self.selected_room().is_some() && self.person(user).is_some();
        let friend = self.friends.iter().any(|friend| friend.id == user)
            && (self.selected.is_some() || self.dm_with(user).is_some());
        if listed || friend {
            choices.push(MenuChoice::Profile);
        }
        if !me && self.can_message(user) {
            choices.push(MenuChoice::Message);
        }
        if !me && !self.preview && !user.starts_with('@') && self.discord_user.is_some() {
            let blocked = self.is_blocked(user);
            match self.relation(user) {
                Relation::Stranger if !blocked => choices.push(MenuChoice::AddFriend),
                Relation::Incoming => choices.push(MenuChoice::AcceptFriend),
                Relation::Outgoing => choices.push(MenuChoice::CancelFriendRequest),
                Relation::Stranger | Relation::Friend | Relation::Me | Relation::Bot => {}
            }
            choices.push(if blocked {
                MenuChoice::Unblock
            } else {
                MenuChoice::Block
            });
        }
        if !self.preview {
            choices.push(MenuChoice::CopyId);
        }
        choices
    }

    pub(super) fn can_message(&self, user: &str) -> bool {
        self.dm_with(user).is_some()
            || (!self.preview
                && (user.starts_with('@')
                    || self.discord_friends.iter().any(|friend| friend == user)
                    || (self.discord_user.is_some()
                        && self.discord_server_open()
                        && self.person(user).is_some())))
    }

    pub(super) fn discord_server_open(&self) -> bool {
        self.selected
            .as_deref()
            .and_then(discord::parse_room)
            .is_some_and(|(guild, _)| guild != discord::DM_GUILD)
    }

    pub(super) fn dm_with(&self, user: &str) -> Option<&ChatRoom> {
        self.rooms
            .iter()
            .map(Arc::as_ref)
            .find(|room| room.direct && room.person.as_deref() == Some(user))
    }

    fn room_choices(&self, id: &str) -> Vec<MenuChoice> {
        let Some(room) = self.rooms.iter().find(|room| room.id == id) else {
            return vec![];
        };
        let mut choices = vec![];
        if !self.preview && unread(room) {
            choices.push(MenuChoice::MarkRead);
        }
        let connected = self.voice.active() && self.voice.room.as_deref() == Some(id);
        if room.voice && !connected && self.can_join_voice(id) {
            choices.push(MenuChoice::JoinVoice);
        }
        if room.voice_chat() {
            choices.push(MenuChoice::OpenChat);
        }
        if room.person.is_some() {
            choices.push(MenuChoice::Profile);
        }
        if room.direct && !room.request && !self.preview {
            choices.push(if self.pinned.contains(&room.id) {
                MenuChoice::Unpin
            } else {
                MenuChoice::Pin
            });
        }
        if room.direct && !connected && self.can_join_voice(id) {
            choices.push(MenuChoice::Call);
        }
        if room.network.is_bridged() && !self.preview {
            choices.push(if self.media_trusted.contains(&room.id) {
                MenuChoice::DistrustMedia
            } else {
                MenuChoice::TrustMedia
            });
        }
        if self.one_to_one_of(room)
            && room.network.is_bridged()
            && !self.preview
            && self.social.supports(room.network, selixyyap_model::social::Capability::Block)
        {
            choices.push(MenuChoice::Block);
        }
        let discord = room.network == Network::Discord
            && room.direct
            && !self.preview
            && self.discord_user.is_some();
        if discord && let Some(person) = &room.person {
            choices.push(MenuChoice::AddNote);
            let friend = self.friends.iter().find(|friend| &friend.id == person);
            match friend.map(|friend| friend.nickname.is_some()) {
                Some(false) => choices.push(MenuChoice::AddNickname),
                Some(true) => choices.push(MenuChoice::EditNickname),
                None => {}
            }
            if !room.request {
                choices.push(MenuChoice::CloseDm);
            }
            choices.extend(self.relationship_choices(person));
        }
        if discord && !room.request {
            choices.push(if room.muted {
                MenuChoice::Unmute
            } else {
                MenuChoice::Mute
            });
        }
        if discord && room.person.is_none() && !room.request && self.discord_online {
            choices.push(MenuChoice::LeaveGroup);
        }
        if !self.preview
            && room.network.messenger().is_some_and(|known| known.leaves_groups)
            && room.group.is_group
            && !room.group.community
            && !room.request
        {
            choices.push(MenuChoice::LeaveGroup);
        }
        if room.network == Network::Discord
            && !room.direct
            && !room.locked
            && room.parent.is_none()
        {
            if room.voice {
                choices.push(MenuChoice::ChannelMute);
            } else {
                choices.extend(self.notification_choices());
            }
        }
        if !self.preview && room.parent.is_none() && !room.request {
            choices.push(self.archive_choice(id));
        }
        if !self.preview {
            choices.extend([MenuChoice::CopyLink, MenuChoice::CopyId]);
        }
        let one_to_one = room.direct && room.person.is_some();
        if !self.preview && one_to_one && room.network == Network::Discord {
            choices.push(MenuChoice::CopyChannelId);
        }
        choices
    }

    pub(super) fn relationship_choices(&self, person: &str) -> Vec<MenuChoice> {
        let has = |list: &[String]| list.iter().any(|listed| listed == person);
        let blocked = self.is_blocked(person);
        let friendship = match self.relation(person) {
            Relation::Friend => Some(MenuChoice::Unfriend),
            Relation::Stranger if !blocked => Some(MenuChoice::AddFriend),
            Relation::Incoming => Some(MenuChoice::AcceptFriend),
            Relation::Outgoing => Some(MenuChoice::CancelFriendRequest),
            Relation::Stranger | Relation::Me | Relation::Bot => None,
        };
        let ignore = if has(&self.discord_ignored) {
            MenuChoice::Unignore
        } else {
            MenuChoice::Ignore
        };
        let block = if blocked {
            MenuChoice::Unblock
        } else {
            MenuChoice::Block
        };
        friendship.into_iter().chain([ignore, block]).collect()
    }

    fn server_choices(&self, id: &str) -> Vec<MenuChoice> {
        let mut choices = vec![];
        if self.preview {
            return choices;
        }
        if self.unread_channels(id).next().is_some() {
            choices.push(MenuChoice::MarkRead);
        }
        choices.push(self.archive_choice(id));
        choices.extend([MenuChoice::CopyLink, MenuChoice::CopyId]);
        choices
    }

    pub fn is_folder(&self, id: &str) -> bool {
        self.folder_servers(id).next().is_some()
    }

    fn folder_servers(&self, id: &str) -> impl Iterator<Item = &ChatServer> {
        self.servers
            .iter()
            .map(Arc::as_ref)
            .filter(move |server| server.folder.as_ref().is_some_and(|folder| folder.id == id))
    }

    fn folder_choices(&self, id: &str) -> Vec<MenuChoice> {
        if !self.preview && self.unread_in_folder(id).next().is_some() {
            vec![MenuChoice::MarkRead]
        } else {
            vec![]
        }
    }

    fn unread_in_folder(&self, id: &str) -> impl Iterator<Item = &ChatRoom> {
        self.folder_servers(id)
            .flat_map(|server| self.unread_channels(&server.id))
    }

    fn unread_channels(&self, id: &str) -> impl Iterator<Item = &ChatRoom> {
        let channels = self
            .servers
            .iter()
            .find(|server| server.id == id)
            .map(|server| server.channels.as_slice())
            .unwrap_or_default();
        self.rooms
            .iter()
            .map(Arc::as_ref)
            .filter(move |room| channels.contains(&room.id) && unread(room))
    }
}

pub(super) fn unread(room: &ChatRoom) -> bool {
    room.unread > 0 || room.mentions > 0
}

pub fn network_link(id: &str) -> String {
    match id.strip_prefix(discord::PREFIX) {
        Some(discord) => format!(
            "https://discord.com/channels/{}",
            discord.replacen(':', "/", 1)
        ),
        None => match id.split_once(':') {
            Some((_, server)) => format!("https://matrix.to/#/{id}?via={server}"),
            None => format!("https://matrix.to/#/{id}"),
        },
    }
}

pub fn network_id(id: &str) -> &str {
    if let Some(item) = id.strip_prefix(selixyyap_model::discord_ids::ITEM_PREFIX) {
        return item;
    }
    match id.strip_prefix(discord::PREFIX) {
        Some(discord) => discord.rsplit(':').next().unwrap_or(discord),
        None => id,
    }
}

const NEW_GROUP_FRIENDS: usize = GROUP_LIMIT - 1;

impl Application {
    pub(super) fn navigate(&mut self, navigation: Navigation) -> Vec<Effect> {
        let in_archives = self.state.dm_screen == Some(DmScreen::Archives);
        if self.state.navigation == navigation && !in_archives {
            return vec![];
        }
        if let Navigation::Server(id) = &navigation
            && !self.state.servers.iter().any(|server| &server.id == id)
        {
            return vec![];
        }
        self.state.navigation = navigation;
        let effects = self.restore_selection();
        self.state.dm_screen = None;
        self.state.add_friend = None;
        self.state.browse = None;
        effects
    }

    pub(super) fn open(&mut self, id: String, chat: bool) -> Vec<Effect> {
        let Some(room) = self.state.rooms.iter().find(|room| room.id == id) else {
            return self.open_thread(id, false);
        };
        let navigation = if room.direct {
            Some(Navigation::DirectMessages)
        } else {
            self.state
                .servers
                .iter()
                .find(|server| server.channels.contains(&id))
                .map(|server| Navigation::Server(server.id.clone()))
        };
        let crossing = !self.state.nav_walking
            && navigation
                .as_ref()
                .is_some_and(|navigation| *navigation != self.state.navigation);
        if crossing {
            let previous = self.state.place();
            self.state
                .record_visit(previous, &HistoryPlace::Room(id.clone()));
            self.state.nav_walking = true;
        }
        let mut effects = navigation
            .map(|navigation| self.dispatch(Action::Navigate(navigation)))
            .unwrap_or_default();
        effects.extend(self.select_showing(id, chat));
        if crossing {
            self.state.nav_walking = false;
        }
        effects
    }

    pub(super) fn toggle_switcher(&mut self) -> Vec<Effect> {
        if self.state.switcher.take().is_some() || self.state.dialog_open() {
            return vec![];
        }
        self.state.switcher = Some(String::new());
        if self.state.discord_linked {
            return self.ask_places_used();
        }
        vec![]
    }

    pub(super) fn switch_to(&mut self, id: String) -> Vec<Effect> {
        self.state.switcher = None;
        if self.state.servers.iter().any(|server| server.id == id) {
            self.navigate(Navigation::Server(id))
        } else {
            self.open(id, false)
        }
    }

    pub(super) fn go_to_call(&mut self) -> Vec<Effect> {
        let state = &self.state;
        let Some(id) = state.voice.room.clone().filter(|_| state.voice.active()) else {
            return vec![];
        };
        let showing = state
            .selected_room()
            .is_some_and(|room| room.id == id && state.in_scope(room))
            && state.dm_screen.is_none()
            && state.browse.is_none();
        if showing {
            return vec![];
        }
        self.open(id, false)
    }

    pub(super) fn show_voice_chat(&mut self, chat: bool) -> Vec<Effect> {
        match self.state.selected.clone() {
            Some(id) if self.state.voice_chat != chat => self.show_room(id, chat),
            _ => vec![],
        }
    }

    pub(super) fn open_thread(&mut self, id: String, beside: bool) -> Vec<Effect> {
        let in_server = discord::parse_room(&id).is_some_and(|(guild, _)| {
            guild != discord::DM_GUILD
                && self
                    .state
                    .servers
                    .iter()
                    .any(|server| server.id == discord::server_id(guild))
        });
        if !in_server || self.state.preview || !self.state.discord_online {
            return vec![];
        }
        if beside {
            self.pending_aside = Some(id.clone());
        } else {
            self.pending_open = Some(id.clone());
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::OpenThread { room: id, beside },
        ))]
    }

    pub(super) fn thread_opened(&mut self, room: String, result: Result<(), String>) {
        if let Err(error) = result {
            let opening = self.pending_open.take_if(|pending| *pending == room);
            let beside = self.pending_aside.take_if(|pending| *pending == room);
            if opening.is_some() || beside.is_some() {
                self.state.notice = Some(error);
            }
        }
    }

    pub(super) fn select_room(&mut self, id: String) -> Vec<Effect> {
        let voice = &self.state.voice;
        let in_call = voice.active() && voice.room.as_ref() == Some(&id);
        let joins = self
            .state
            .rooms
            .iter()
            .find(|room| room.id == id && room.voice && self.state.in_scope(room))
            .filter(|_| !in_call && self.state.can_join_voice(&id))
            .map(|room| room.mentions > 0 && room.voice_chat());
        let Some(chat) = joins else {
            return self.select(id);
        };
        let mut effects = if chat {
            self.select_showing(id.clone(), true)
        } else {
            vec![]
        };
        effects.extend(self.dispatch(Action::RequestJoinVoice(id)));
        effects
    }

    pub(super) fn message_person(&mut self, user: String) -> Vec<Effect> {
        if let Some(room) = self.state.dm_with(&user) {
            let room = room.id.clone();
            return self.dispatch(Action::Open(room));
        }
        if !self.state.can_message(&user) {
            return vec![];
        }
        self.starting_dm = true;
        let discord = !user.starts_with('@');
        vec![Effect::Backend(Command::StartDm { id: user, discord })]
    }

    pub(super) fn message_from_profile(&mut self, user: String, text: String) -> Vec<Effect> {
        if text.trim().is_empty()
            || !self
                .state
                .person_choices(&user)
                .contains(&MenuChoice::Message)
        {
            return vec![];
        }
        self.state.profile = None;
        self.pending_message = Some(PendingMessage {
            user: user.clone(),
            text,
            shown: false,
        });
        self.message_person(user)
    }

    pub(super) fn send_pending_message(&mut self) -> Vec<Effect> {
        let Some(pending) = &mut self.pending_message else {
            return vec![];
        };
        let dm = self
            .state
            .dm_with(&pending.user)
            .map(|room| room.id.clone());
        let Some(room) = dm.filter(|dm| self.state.selected.as_ref() == Some(dm)) else {
            if pending.shown {
                self.pending_message = None;
            }
            return vec![];
        };
        pending.shown = true;
        if !self.state.room_ready || self.state.sending.is_some() {
            return vec![];
        }
        let text = self
            .pending_message
            .take()
            .map(|pending| pending.text)
            .unwrap_or_default();
        self.send_text_in(room, text)
    }

    pub(super) fn mark_read(&mut self, id: String) -> Vec<Effect> {
        if self.state.selected.as_deref() == Some(id.as_str()) {
            self.state.caught_up = true;
        }
        if !self.menu_choices(&id).contains(&MenuChoice::MarkRead) {
            return vec![];
        }
        let sync = self.state.sync_discord_reads;
        let rooms: Vec<String> = if self.state.servers.iter().any(|server| server.id == id) {
            self.state
                .unread_channels(&id)
                .map(|room| room.id.clone())
                .collect()
        } else if self.state.is_folder(&id) {
            self.state
                .unread_in_folder(&id)
                .map(|room| room.id.clone())
                .collect()
        } else if self.state.is_category(&id) {
            self.unread_in_category(&id)
        } else {
            vec![id]
        };
        if rooms
            .iter()
            .any(|room| self.state.selected.as_deref() == Some(room.as_str()))
        {
            self.state.caught_up = true;
        }
        rooms
            .into_iter()
            .map(|room| Effect::Backend(Command::MarkRead { room, sync }))
            .collect()
    }

    pub(super) fn pin(&mut self, room: String, pinned: bool) -> Vec<Effect> {
        let choice = if pinned {
            MenuChoice::Pin
        } else {
            MenuChoice::Unpin
        };
        if self.state.menu_choices(&room).contains(&choice) {
            self.state.pinned.retain(|id| *id != room);
            if pinned {
                self.state.pinned.push(room);
            }
            self.state.people_changed();
        }
        vec![]
    }

    pub(super) fn move_pinned(&mut self, room: &str, onto: &str) -> Vec<Effect> {
        let pinned = &mut self.state.pinned;
        let from = pinned.iter().position(|id| id == room);
        let to = pinned.iter().position(|id| id == onto);
        if let Some((from, to)) = from.zip(to).filter(|(from, to)| from != to) {
            let moved = pinned.remove(from);
            pinned.insert(to, moved);
            self.state.people_changed();
        }
        vec![]
    }

    pub(super) fn close_dm(&mut self, room: String) -> Vec<Effect> {
        if !self
            .state
            .menu_choices(&room)
            .contains(&MenuChoice::CloseDm)
        {
            return vec![];
        }
        self.state.pinned.retain(|id| *id != room);
        self.state.people_changed();
        vec![Effect::Backend(Command::Discord(DiscordCommand::CloseDm {
            room,
        }))]
    }

    pub(super) fn ask_leave_group(&mut self, room: String) -> Vec<Effect> {
        let choices = self.menu_choices(&room);
        let community = choices.contains(&MenuChoice::LeaveCommunity);
        if !community && !choices.contains(&MenuChoice::LeaveGroup) {
            return vec![];
        }
        let name = self
            .state
            .rooms
            .iter()
            .find(|known| known.id == room)
            .map(|known| known.name.clone())
            .unwrap_or_default();
        self.state.leave = Some(LeaveDialog {
            bridged: Network::of(&room).is_bridged(),
            community,
            place: room,
            name,
            group: true,
            silent: false,
            leaving: false,
            error: None,
        });
        vec![]
    }

    pub(super) fn mute_dm(&self, room: String, muting: Muting) -> Vec<Effect> {
        let choice = if muting == Muting::Off {
            MenuChoice::Unmute
        } else {
            MenuChoice::Mute
        };
        if !self.state.menu_choices(&room).contains(&choice) {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(DiscordCommand::Mute {
            room,
            muting,
        }))]
    }

    pub(super) fn open_new_dm(&mut self) -> Vec<Effect> {
        if self.state.preview {
            return vec![];
        }
        self.state.new_dm = Some(NewDm::default());
        vec![Effect::Backend(Command::FindPeople {
            query: String::new(),
        })]
    }

    pub(super) fn toggle_new_dm(&mut self, id: String) -> Vec<Effect> {
        let Some(new_dm) = self.state.new_dm.as_mut().filter(|new_dm| !new_dm.starting) else {
            return vec![];
        };
        new_dm.error = None;
        if let Some(index) = new_dm.chosen.iter().position(|chosen| chosen.id == id) {
            new_dm.chosen.remove(index);
            return vec![];
        }
        let picked = new_dm
            .people()
            .find(|person| person.discord && person.id == id)
            .cloned();
        if let Some(person) = picked.filter(|_| new_dm.chosen.len() < NEW_GROUP_FRIENDS) {
            new_dm.chosen.push(person);
        }
        vec![]
    }

    pub(super) fn start_new_dm(&mut self) -> Vec<Effect> {
        let Some(new_dm) = self
            .state
            .new_dm
            .as_ref()
            .filter(|new_dm| !new_dm.starting && !new_dm.chosen.is_empty())
        else {
            return vec![];
        };
        let users: Vec<String> = new_dm.chosen.iter().map(|chosen| chosen.id.clone()).collect();
        if let [only] = new_dm.chosen.as_slice() {
            let only = only.clone();
            return self.start_dm(only);
        }
        if let Some(new_dm) = self.state.new_dm.as_mut() {
            new_dm.starting = true;
            new_dm.error = None;
        }
        vec![Effect::Backend(Command::Discord(DiscordCommand::AddToGroup {
            room: None,
            users,
        }))]
    }

    pub(super) fn start_dm(&mut self, contact: Contact) -> Vec<Effect> {
        let Some(new_dm) = self.state.new_dm.as_mut().filter(|new_dm| !new_dm.starting) else {
            return vec![];
        };
        new_dm.starting = true;
        new_dm.error = None;
        vec![Effect::Backend(Command::StartDm {
            id: contact.id,
            discord: contact.discord,
        })]
    }

    pub(super) fn load_pictures(&mut self, urls: Vec<String>) -> Vec<Effect> {
        if self.state.account.is_none() {
            return vec![];
        }
        let wanted: Vec<String> = urls
            .into_iter()
            .filter(|url| self.requested_pictures.insert(url.clone()))
            .collect();
        for url in &wanted {
            self.let_go_emoji.remove(url);
        }
        if wanted.is_empty() || self.state.preview {
            vec![]
        } else {
            picture_effects(wanted)
        }
    }

    pub(super) fn load_pictures_first(&mut self, urls: Vec<String>) -> Vec<Effect> {
        if self.state.account.is_none() {
            return vec![];
        }
        let wanted: Vec<String> = urls
            .into_iter()
            .filter(|url| !url.is_empty() && !self.state.pictures.contains_key(url))
            .collect();
        if wanted.is_empty() || self.state.preview {
            return vec![];
        }
        for url in &wanted {
            self.let_go_emoji.remove(url);
        }
        self.requested_pictures.extend(wanted.iter().cloned());
        picture_effects(wanted)
    }

    pub(super) fn walk_history(&mut self, back: bool) -> Vec<Effect> {
        let state = &mut self.state;
        let current = state.place();
        let target = loop {
            let stack = if back {
                &mut state.nav_back
            } else {
                &mut state.nav_forward
            };
            let Some(place) = stack.pop() else {
                return vec![];
            };
            if Some(&place) != current.as_ref() && state.place_exists(&place) {
                break place;
            }
        };
        if let Some(current) = current {
            let other = if back {
                &mut state.nav_forward
            } else {
                &mut state.nav_back
            };
            other.push(current);
        }
        state.nav_walking = true;
        let effects = self.show_place(target);
        self.state.nav_walking = false;
        effects
    }

    fn show_place(&mut self, place: HistoryPlace) -> Vec<Effect> {
        match place {
            HistoryPlace::Room(id) => self.open(id, false),
            HistoryPlace::Dm(screen) => {
                let mut effects = self.navigate(Navigation::DirectMessages);
                effects.extend(self.open_dm_screen(screen));
                effects
            }
            HistoryPlace::Browse(server) => {
                let mut effects = self.navigate(Navigation::Server(server));
                effects.extend(self.open_browse());
                effects
            }
        }
    }

    pub(super) fn select(&mut self, id: String) -> Vec<Effect> {
        self.select_showing(id, false)
    }

    fn select_showing(&mut self, id: String, chat: bool) -> Vec<Effect> {
        let changes = self.state.selected.as_ref() != Some(&id)
            && self
                .state
                .rooms
                .iter()
                .any(|room| room.id == id && self.state.in_scope(room));
        let mut effects = if changes { self.close_aside() } else { vec![] };
        if changes {
            self.state.interaction_failed = None;
        }
        effects.extend(self.show_room(id, chat));
        effects.extend(self.ask_activity());
        effects
    }

    fn show_room(&mut self, id: String, chat: bool) -> Vec<Effect> {
        let Some(room) = self
            .state
            .rooms
            .iter()
            .find(|room| room.id == id && self.state.in_scope(room))
        else {
            return vec![];
        };
        let chat = chat && room.voice_chat();
        let voice_room = room.voice && !chat;
        let locked = room.locked;
        let forum = room.forum;
        let read_marker = (room.unread > 0 || room.mentions > 0)
            .then(|| room.last_read.clone())
            .flatten();
        let seen = room.last_read.clone();
        self.held_unread.take_if(|held| *held != id);
        if !self.state.nav_walking {
            let previous = self.state.place();
            self.state
                .record_visit(previous, &HistoryPlace::Room(id.clone()));
        }
        self.remember_view();
        self.last_selected
            .insert(self.state.navigation.clone(), id.clone());
        self.state.dm_screen = None;
        self.state.add_friend = None;
        self.state.browse = None;
        self.state.pending_watch.take_if(|(room, _)| *room != id);
        if self.state.selected.as_ref() != Some(&id) {
            self.state.places_used.visit(&id, selixyyap_i18n::clock::now_ms());
        }
        self.state.selected = Some(id.clone());
        self.state.voice_chat = chat;
        self.state.confirm_delete = None;
        self.state.confirm_end_poll = None;
        self.state.poll_draft = None;
        self.state.forwarding = None;
        self.state.viewer = None;
        self.state.video = None;
        self.state.voice_message = None;
        self.state.profile = None;
        self.state.room_ready = self.state.preview || voice_room;
        self.state.loading_history = false;
        self.state.history_start = self.state.preview;
        self.state.history_unavailable = false;
        self.state.history_failed = false;
        self.state.detached = false;
        self.state.loading_later = false;
        self.state.later_failed = false;
        self.state.jump = None;
        self.seeking = None;
        self.focusing = false;
        self.state.first_unread = None;
        self.state.caught_up = false;
        self.read_marker = read_marker.map(|marker| (marker, false));
        self.divider_waits = false;
        self.state.seen = seen;
        self.placing_seen = true;
        self.state.notice = None;
        self.state.messages = Arc::new(vec![]);
        self.visible_messages.clear();
        self.state.members = None;
        if !self.state.preview
            && !voice_room
            && let Some(index) = self.shown.iter().position(|shown| shown.room == id)
        {
            let shown = self.shown.remove(index);
            self.state.messages = shown.messages;
            self.state.members = shown.members;
            self.state.room_ready = true;
            self.show_sent_commands();
        }
        self.state.selection_version = self.state.selection_version.wrapping_add(1);
        self.state.typing.clear();
        self.state.mention_query = None;
        self.state.mention_groups.clear();
        self.state.found_members.clear();
        self.state.role = None;
        self.state.pins = None;
        if self.state.search.is_some() && self.state.search_shown().is_none() {
            self.state.search = None;
        }
        self.state.add_people = None;
        self.state.topic = None;
        self.searched.clear();
        let mut effects = self.close_threads();
        effects.extend(self.close_forum());
        self.state.new_thread = None;
        if self.state.preview {
            if !voice_room {
                self.state.messages = Arc::new(self.samples.get(&id).cloned().unwrap_or_default());
                self.state.members = Some(Ok(Arc::new(preview_members(&id))));
            }
        } else if voice_room {
            effects.push(Effect::Backend(Command::CloseRoom));
        } else if forum && !locked {
            self.state.room_ready = true;
            effects.push(Effect::Backend(Command::CloseRoom));
            effects.extend(self.show_forum(id));
            effects.extend(self.mark_discord_read());
        } else if locked {
            self.state.room_ready = true;
            self.state.notice =
                Some("Your roles on this Discord server don't let you read this channel.".into());
            effects.push(Effect::Backend(Command::CloseRoom));
        } else {
            effects.extend(self.bridge_directory(&id));
            effects.push(Effect::Backend(Command::Open(id)));
            if self.state.messages.is_empty()
                && let Some((marker, false)) = self.read_marker.clone()
                && discord::item_order(&marker).is_some()
            {
                self.read_marker = Some((marker.clone(), true));
                effects.extend(self.focus(marker));
            }
        }
        effects
    }

    pub(super) fn restore_selection(&mut self) -> Vec<Effect> {
        let remembered = self.last_selected.get(&self.state.navigation);
        let next = self
            .state
            .rooms
            .iter()
            .map(Arc::as_ref)
            .find(|room| {
                Some(&room.id) == remembered
                    && self.state.in_scope(room)
                    && !self.state.room_archived(room)
            })
            .or_else(|| self.state.scoped_rooms().find(|room| !room.request))
            .map(|room| room.id.clone());
        if let Some(id) = next {
            self.select(id)
        } else {
            self.deselect()
        }
    }

    pub(super) fn deselect(&mut self) -> Vec<Effect> {
        let mut effects = self.close_aside();
        effects.extend(self.close_room());
        effects
    }

    pub(super) fn let_go_unread(&mut self) {
        let aside = self.state.aside.as_ref().map(|aside| &aside.room);
        let selected = self.state.selected.as_ref();
        self.held_unread
            .take_if(|held| Some(&*held) != selected && Some(&*held) != aside);
    }

    fn close_room(&mut self) -> Vec<Effect> {
        self.held_unread = None;
        let mut effects = self.close_threads();
        effects.extend(self.close_forum());
        self.remember_view();
        self.state.selected = None;
        self.state.confirm_delete = None;
        self.state.confirm_end_poll = None;
        self.state.poll_draft = None;
        self.state.forwarding = None;
        self.state.viewer = None;
        self.state.video = None;
        self.state.voice_message = None;
        self.state.room_ready = false;
        self.state.loading_history = false;
        self.state.history_start = false;
        self.state.history_unavailable = false;
        self.state.history_failed = false;
        self.state.detached = false;
        self.state.loading_later = false;
        self.state.later_failed = false;
        self.seeking = None;
        self.focusing = false;
        self.state.first_unread = None;
        self.read_marker = None;
        self.divider_waits = false;
        self.state.seen = None;
        self.placing_seen = false;
        self.state.notice = None;
        self.state.messages = Arc::new(vec![]);
        self.visible_messages.clear();
        self.state.members = None;
        self.state.topic = None;
        self.state.selection_version = self.state.selection_version.wrapping_add(1);
        if !self.state.preview {
            effects.push(Effect::Backend(Command::CloseRoom));
        }
        effects
    }

    pub(super) fn show_lists(&mut self) -> Vec<Effect> {
        #[cfg(feature = "discord")]
        let discord_servers: Vec<Arc<ChatServer>> =
            self.discord_index.servers().cloned().collect();
        #[cfg(not(feature = "discord"))]
        let discord_servers: Vec<Arc<ChatServer>> = Vec::new();
        let groups = self.group_servers().to_vec();
        let discord_servers = super::group_servers::merge(
            &discord_servers,
            &groups,
            &self.state.group_places,
        );
        #[cfg(feature = "discord")]
        let discord_rooms = self.discord_index.rooms();
        #[cfg(not(feature = "discord"))]
        let discord_rooms = std::iter::empty();
        let rooms = chat::sync_list(
            &mut self.state.rooms,
            self.matrix_rooms
                .iter()
                .chain(discord_rooms)
                .chain(self.bridge_rooms.iter()),
        );
        let servers = chat::sync_list(
            &mut self.state.servers,
            self.matrix_servers.iter().chain(discord_servers.iter()),
        );
        if rooms || servers {
            self.state.list_changes = self.state.list_changes.wrapping_add(1);
        }
        if let Navigation::Server(id) = &self.state.navigation
            && !self.state.servers.iter().any(|server| &server.id == id)
        {
            self.state.navigation = Navigation::DirectMessages;
        }
        if self.state.dm_screen.is_some() && self.state.navigation == Navigation::DirectMessages {
            return vec![];
        }
        match &self.state.browse {
            Some(browse) if Navigation::Server(browse.server.clone()) == self.state.navigation => {
                return vec![];
            }
            Some(_) => self.state.browse = None,
            None => {}
        }
        if !self
            .state
            .rooms
            .iter()
            .any(|room| Some(&room.id) == self.state.selected.as_ref() && self.state.in_scope(room))
        {
            return self.restore_selection();
        }
        vec![]
    }
}
