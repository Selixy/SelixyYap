use super::{members, *};

impl Application {
    pub(super) fn open_dm_screen(&mut self, screen: DmScreen) -> Vec<Effect> {
        if self.state.dm_screen == Some(screen)
            || self.state.navigation != Navigation::DirectMessages
        {
            return vec![];
        }
        let open = self.state.dm_screen.is_some();
        self.state.add_friend = None;
        if !self.state.nav_walking {
            let previous = self.state.place();
            self.state.record_visit(previous, &HistoryPlace::Dm(screen));
        }
        self.state.dm_screen = Some(screen);
        if open { vec![] } else { self.deselect() }
    }

    pub(super) fn add_friend(&mut self, username: String) -> Vec<Effect> {
        let username = username.trim().trim_start_matches('@').to_lowercase();
        let Some(dialog) = self
            .state
            .add_friend
            .as_mut()
            .filter(|dialog| !dialog.sending)
        else {
            return vec![];
        };
        if username.is_empty() {
            return vec![];
        }
        dialog.sending = true;
        dialog.outcome = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::AddFriend { username },
        ))]
    }

    pub(super) fn set_custom_status(
        &mut self,
        emoji: Option<String>,
        text: String,
        clear_after: ClearAfter,
    ) -> Vec<Effect> {
        let text = text.trim().to_owned();
        let emoji = emoji.filter(|emoji| !emoji.is_empty());
        if text.is_empty() && emoji.is_none() {
            return self.dispatch(Action::ClearCustomStatus);
        }
        let (emoji, emoji_id) = match emoji {
            Some(name) if name.contains(':') => match self.status_emoji(&name) {
                Ok(found) => (
                    Some(found.text.trim_matches(':').to_owned()),
                    Some(found.id),
                ),
                Err(error) => {
                    if let Some(editor) = &mut self.state.status_editor {
                        editor.error = Some(error.into());
                    }
                    return vec![];
                }
            },
            emoji => (emoji, None),
        };
        let status = chat::CustomStatus {
            text,
            emoji,
            emoji_id,
            expires_at_ms: clear_after.at(chrono::Local::now()),
        };
        self.save_status(Some(status))
    }

    pub(super) fn answer_request(&self, accept: bool) -> Vec<Effect> {
        match self.state.selected_room() {
            Some(room) if room.request && self.state.discord_online => {
                vec![Effect::Backend(Command::Discord(
                    DiscordCommand::AnswerRequest {
                        room: room.id.clone(),
                        accept,
                    },
                ))]
            }
            _ => vec![],
        }
    }

    pub(super) fn show_panel_profile(&mut self) -> Vec<Effect> {
        let room = self.state.one_to_one().filter(|_| self.state.profile_panel);
        let Some((room, person)) = room.and_then(|room| {
            let person = room
                .person
                .clone()
                .or_else(|| room.network.is_bridged().then(|| room.id.clone()))?;
            Some((room, person))
        }) else {
            self.state.panel_profile = None;
            return vec![];
        };
        if self
            .state
            .panel_profile
            .as_ref()
            .is_some_and(|view| view.profile.id == person)
        {
            return vec![];
        }
        let fetch = room.network == Network::Discord && !self.state.preview;
        let (room, profile) = (room.id.clone(), dm_profile(room, person.clone()));
        self.state.panel_profile = Some(Arc::new(ProfileView {
            profile,
            large: false,
            loading: fetch,
            kept: false,
            note: None,
            ..Default::default()
        }));
        if fetch {
            vec![Effect::Backend(Command::Discord(DiscordCommand::Profile {
                room,
                user: person,
                effect: self.state.cosmetics.effects,
                frame: self.state.cosmetics.frames,
            }))]
        } else {
            vec![]
        }
    }

    pub(super) fn mark_discord_read(&self) -> Vec<Effect> {
        match self.state.selected_room() {
            Some(room)
                if self.state.room_ready
                    && !self.state.detached
                    && (room.forum || self.state.reading && self.read_marker.is_none())
                    && room.network == Network::Discord
                    && (room.unread > 0 || room.mentions > 0)
                    && self.held_unread.as_ref() != Some(&room.id) =>
            {
                vec![Effect::Backend(Command::MarkRead {
                    room: room.id.clone(),
                    sync: self.state.sync_discord_reads,
                })]
            }
            _ => vec![],
        }
    }

    pub(super) fn list_discord(&mut self) -> Vec<Effect> {
        #[allow(unused_mut, reason = "only builds with Discord add to it")]
        let mut effects = vec![];
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            let rung: Vec<String> = self
                .discord_index
                .rooms()
                .filter(|room| room.incoming)
                .map(|room| room.id.clone())
                .collect();
            self.discord_index
                .update(snapshot, self.state.show_hidden_channels);
            let silent = self.state.do_not_disturb();
            for room in self.discord_index.rooms() {
                if room.incoming
                    && !silent
                    && !rung.contains(&room.id)
                    && self.state.voice.room.as_ref() != Some(&room.id)
                {
                    let caller = room.people.first();
                    effects.push(Effect::Notify(chat::Alert {
                        room: room.id.clone(),
                        title: room.name.clone(),
                        body: match caller {
                            Some(caller) if room.person.is_none() => {
                                format!("{} is calling", caller.name)
                            }
                            _ => "Incoming call".into(),
                        },
                        picture: room
                            .avatar
                            .as_ref()
                            .and_then(|avatar| self.state.pictures.get(avatar).cloned()),
                        call: true,
                        mention: false,
                    }));
                }
            }
        }
        effects.extend(self.show_lists());
        effects
    }

    #[cfg(feature = "discord")]
    pub fn linking(&mut self, progress: selixyyap_model::discord_link::Progress) -> Vec<Effect> {
        use selixyyap_model::discord_link::Progress;
        let Some(link) = &mut self.state.discord_link else {
            return vec![];
        };
        match progress {
            Progress::Code(address) => *link = DiscordLink::Code(address),
            Progress::Scanned(name) => *link = DiscordLink::Scanned(name),
            Progress::Captcha(page) => {
                *link = DiscordLink::Captcha(page.clone());
                return vec![Effect::OpenPage(page)];
            }
            Progress::Expired if *link == DiscordLink::Starting => {
                *link = DiscordLink::Failed(
                    "Discord's login service closed the connection. Try again.".into(),
                );
            }
            Progress::Expired => {
                *link = DiscordLink::Starting;
                return vec![Effect::LinkDiscord];
            }
            Progress::Failed(error) => *link = DiscordLink::Failed(error),
            Progress::Linked => {
                self.state.discord_link = None;
                return self.linked();
            }
            _ => {}
        }
        vec![]
    }

    pub(super) fn save_status(&mut self, status: Option<chat::CustomStatus>) -> Vec<Effect> {
        let Some(editor) = self
            .state
            .status_editor
            .as_mut()
            .filter(|editor| !editor.saving)
        else {
            return vec![];
        };
        editor.saving = true;
        editor.error = None;
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::SetCustomStatus(status),
        ))]
    }

    pub(super) fn status_emoji(&self, name: &str) -> Result<chat::CustomEmoji, &'static str> {
        #[cfg(feature = "discord")]
        if let Some(snapshot) = &self.discord {
            if !snapshot
                .account
                .as_ref()
                .is_some_and(|account| account.premium_type > 0)
            {
                return Err("A custom emoji in a status needs Discord Nitro.");
            }
            return snapshot
                .servers
                .iter()
                .flat_map(|server| server.emojis.iter())
                .find(|emoji| {
                    emoji.available
                        && (format!(":{}:", emoji.name) == name
                            || format!("{}:{}", emoji.name, emoji.id) == name)
                })
                .map(|emoji| chat::CustomEmoji {
                    text: format!(":{}:", emoji.name),
                    id: emoji.id.clone(),
                    animated: emoji.animated,
                    usable: true,
                    picture: selixyyap_discord::ready::custom_emoji(
                        &emoji.id,
                        emoji.animated,
                        chat::EMOJI_PICTURE_SIZE,
                    ),
                })
                .ok_or("None of your servers has that emoji.");
        }
        let _ = name;
        Err("Discord isn't linked on this device.")
    }

    pub(super) fn change_relationship(
        &self,
        user: String,
        change: chat::RelationshipChange,
        location: &'static str,
    ) -> Vec<Effect> {
        if self.state.discord_user.is_none() || self.state.preview {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::Relationship {
                user,
                change,
                location,
            },
        ))]
    }

    pub(super) fn ask_person(
        &mut self,
        user: String,
        ask: PersonAsk,
        location: &'static str,
    ) -> Vec<Effect> {
        if self.state.discord_user.is_none()
            || self.state.preview
            || self.state.relation(&user) == Relation::Me
            || user.starts_with('@')
        {
            return vec![];
        }
        if ask == PersonAsk::Call && self.state.skip_call_prompt {
            return self.call_person(user);
        }
        let friend = self.state.friends.iter().find(|friend| friend.id == user);
        let name = self
            .state
            .dm_with(&user)
            .map(|room| room.name.clone())
            .or_else(|| self.state.person(&user).map(|person| person.name))
            .or_else(|| friend.map(|friend| friend.name.clone()))
            .or_else(|| {
                self.state
                    .profile
                    .as_ref()
                    .filter(|view| view.profile.id == user)
                    .map(|view| view.profile.name.clone())
            });
        let Some(name) = name else {
            return vec![];
        };
        let text = match ask {
            PersonAsk::Note => None,
            PersonAsk::Nickname => match friend {
                Some(friend) => Some(friend.nickname.clone().unwrap_or_default()),
                None => return vec![],
            },
            PersonAsk::Call
            | PersonAsk::Unfriend
            | PersonAsk::Block
            | PersonAsk::Unblock => Some(String::new()),
            PersonAsk::ServerNickname | PersonAsk::Timeout | PersonAsk::Kick | PersonAsk::Ban => {
                return vec![];
            }
        };
        self.state.person_dialog = Some(PersonDialog {
            user: user.clone(),
            name,
            ask,
            location,
            text,
            saving: false,
            error: None,
            server: None,
            choice: 0,
        });
        if ask == PersonAsk::Note {
            vec![Effect::Backend(Command::Discord(DiscordCommand::Note {
                user,
            }))]
        } else {
            vec![]
        }
    }

    pub(super) fn answer_person(&mut self, text: String) -> Vec<Effect> {
        let Some(dialog) = self
            .state
            .person_dialog
            .as_mut()
            .filter(|dialog| !dialog.saving && dialog.text.is_some())
        else {
            return vec![];
        };
        let user = dialog.user.clone();
        let location = dialog.location;
        let text = text.trim().to_owned();
        let command = match dialog.ask {
            PersonAsk::Call => {
                self.state.person_dialog = None;
                return self.call_person(user);
            }
            PersonAsk::Note => DiscordCommand::SetNote { user, note: text },
            PersonAsk::Nickname => DiscordCommand::SetNickname {
                user,
                nickname: text,
            },
            PersonAsk::Unfriend | PersonAsk::Block | PersonAsk::Unblock => {
                let change = match dialog.ask {
                    PersonAsk::Block => chat::RelationshipChange::Block,
                    PersonAsk::Unblock => chat::RelationshipChange::Unblock,
                    _ => chat::RelationshipChange::Unfriend,
                };
                self.state.person_dialog = None;
                return self.change_relationship(user, change, location);
            }
            PersonAsk::ServerNickname | PersonAsk::Timeout | PersonAsk::Kick | PersonAsk::Ban => {
                let Some(server) = dialog.server.clone() else {
                    return vec![];
                };
                let change = members::change(dialog.ask, dialog.choice, text);
                DiscordCommand::Member {
                    server,
                    user,
                    change,
                }
            }
        };
        dialog.saving = true;
        dialog.error = None;
        vec![Effect::Backend(Command::Discord(command))]
    }

    #[cfg(feature = "discord")]
    pub(super) fn show_snapshot(
        &mut self,
        snapshot: Arc<selixyyap_discord::service::Snapshot>,
    ) -> Vec<Effect> {
        self.state.discord_online = snapshot.status == selixyyap_discord::service::Status::Online;
        if let Some(account) = &snapshot.account {
            self.state.account_username =
                Some(account.username.clone()).filter(|name| !name.is_empty());
            let reveal = selixyyap_discord::service::Secret::reveal;
            self.state.account_email = account.email.as_ref().map(reveal);
            self.state.account_phone = account.phone.as_ref().map(reveal);
            self.state.account_mfa = account.mfa_enabled;
            self.state.account_adult = account.nsfw_allowed;
        }
        {
            use selixyyap_discord::service::Status;
            self.state.online = self.state.discord_online;
            if let Some(account) = &snapshot.account {
                self.state.account_name = Some(account.name.clone());
                self.state.account_avatar = Some(account.avatar.clone());
                self.state
                    .account_decoration
                    .clone_from(&account.decoration);
                self.state.account_nameplate = account.nameplate.clone().map(Into::into);
            }
            self.state.account_status = Some(match &snapshot.status {
                Status::Online => "Online".into(),
                Status::Connecting => "Connecting to Discord...".into(),
                Status::Reconnecting => "Can't reach Discord. Reconnecting...".into(),
                Status::Offline(reason) => reason.clone(),
                Status::SignedOut => String::new(),
            });
            self.state.discord_connecting =
                matches!(snapshot.status, Status::Connecting | Status::Reconnecting);
        }
        self.state.discord_linked = true;
        self.state.discord_user.clone_from(&snapshot.user_id);
        self.state.discord_presence =
            Some(snapshot.presence.clone()).filter(|presence| !presence.is_empty());
        if !Arc::ptr_eq(&self.state.discord_friends, &snapshot.friends) {
            self.state.discord_friends = snapshot.friends.clone();
            self.state.people_changed();
        }
        use selixyyap_discord::service::Snapshot;
        let earlier = self.discord.as_deref();
        let changed = |same: fn(&Snapshot, &Snapshot) -> bool| {
            earlier.is_none_or(|earlier| !same(earlier, &snapshot))
        };
        if changed(|a, b| Arc::ptr_eq(&a.blocked_list, &b.blocked_list)) {
            self.state.discord_blocked = snapshot
                .blocked_list
                .iter()
                .map(|blocked| chat::Blocked {
                    id: blocked.user_id.clone(),
                    name: blocked.name.clone(),
                    username: blocked.username.clone(),
                    avatar: Some(blocked.avatar.clone()),
                })
                .collect();
            self.state.people_changed();
        }
        self.state.discord_ignored = snapshot.ignored.clone();
        self.state
            .voice_places
            .clone_from(&snapshot.voice_places);
        self.state.discord_names = Some(snapshot.names.clone());
        if changed(|a, b| Arc::ptr_eq(&a.friend_list, &b.friend_list)) {
            self.state.friends = snapshot
                .friend_list
                .iter()
                .map(|friend| chat::Friend {
                    id: friend.user_id.clone(),
                    name: friend.name.clone(),
                    username: friend.username.clone(),
                    nickname: friend.nickname.clone(),
                    avatar: Some(friend.avatar.clone()),
                    decoration: friend.decoration.clone(),
                    presence: friend.presence.map(discord::presence),
                    activity: friend.activity.clone(),
                    activities: friend.activities.clone(),
                    since: friend.since,
                    style: friend.style.map(|style| Arc::new(style.into())),
                    tag: discord::server_tag(friend.tag.clone()),
                })
                .collect();
            self.state.people_changed();
        }
        self.state.custom_status =
            snapshot
                .custom_status
                .as_ref()
                .map(|custom| chat::CustomStatus {
                    text: custom.text.clone(),
                    emoji: custom.emoji_name.clone(),
                    emoji_id: custom.emoji_id.clone(),
                    expires_at_ms: custom.expires_at_ms,
                });
        self.state.discord_show_game = snapshot.show_game;
        self.state.discord_display = snapshot.display;
        self.state.discord_display_sent = snapshot.display;
        self.state.discord_afk_timeout = snapshot
            .afk_timeout
            .unwrap_or(selixyyap_discord::settings::AFK_TIMEOUT);
        self.state.stream_previews_disabled = snapshot.stream_previews_disabled;
        if let Some(account) = &snapshot.account {
            self.state.follow_client_theme(account.standard_theme, account.client_theme.as_ref());
        }
        self.state.discord_developer_mode = snapshot.developer_mode;
        if earlier.is_none_or(|earlier| earlier.privacy != snapshot.privacy) {
            self.state.discord_privacy = snapshot.privacy.clone();
        }
        self.state.soundboard_volume = snapshot
            .soundboard_volume
            .unwrap_or(selixyyap_discord::soundboard::DEFAULT_VOLUME);
        if changed(|a, b| Arc::ptr_eq(&a.join_sounds, &b.join_sounds)) {
            self.state.join_sounds = snapshot
                .join_sounds
                .iter()
                .map(|join| JoinSound {
                    server: join.server.clone(),
                    sound: join.sound.clone(),
                    guild: join.guild.clone(),
                })
                .collect();
        }
        if changed(|a, b| Arc::ptr_eq(&a.own_activities, &b.own_activities)) {
            self.state.discord_activities = snapshot.own_activities.clone();
        }
        let playing = snapshot.playing.as_deref();
        let shown = self.state.discord_playing.as_ref();
        if shown.map(|shown| (shown.name.as_str(), shown.started_ms))
            != playing.map(|playing| (playing.name.as_str(), playing.started_ms))
        {
            self.state.discord_playing = playing.map(|playing| chat::Playing {
                name: playing.name.clone(),
                started_ms: playing.started_ms,
            });
        }
        if changed(|a, b| Arc::ptr_eq(&a.friend_requests, &b.friend_requests)) {
            self.state.friend_requests = snapshot
                .friend_requests
                .iter()
                .map(|request| chat::FriendRequest {
                    id: request.user_id.clone(),
                    name: request.name.clone(),
                    avatar: Some(request.avatar.clone()),
                    incoming: request.incoming,
                    spam: request.spam,
                })
                .collect();
            self.state.people_changed();
        }
        let changed = self.discord.as_ref().is_none_or(|earlier| {
            snapshot.servers.len() != earlier.servers.len()
                || snapshot
                    .servers
                    .iter()
                    .zip(&earlier.servers)
                    .any(|(now, then)| {
                        now.id != then.id
                            || !Arc::ptr_eq(&now.categories, &then.categories)
                            || !Arc::ptr_eq(&now.roles, &then.roles)
                    })
        });
        if changed {
            self.state.category_changes = self.state.category_changes.wrapping_add(1);
        }
        let emoji_changed = self.discord.as_ref().is_none_or(|earlier| {
            snapshot.servers.len() != earlier.servers.len()
                || snapshot
                    .servers
                    .iter()
                    .zip(&earlier.servers)
                    .any(|(now, then)| now.id != then.id || !Arc::ptr_eq(&now.emojis, &then.emojis))
        });
        let stickers_changed = self.discord.as_ref().is_none_or(|earlier| {
            snapshot.servers.len() != earlier.servers.len()
                || snapshot
                    .servers
                    .iter()
                    .zip(&earlier.servers)
                    .any(|(now, then)| {
                        now.id != then.id || !Arc::ptr_eq(&now.stickers, &then.stickers)
                    })
        });
        self.discord = Some(snapshot);
        let mut effects = self.list_discord();
        effects.extend(self.migrate_archived_servers());
        self.refresh_browse();
        effects.extend(self.follow_server_settings());
        effects.extend(self.follow_channel_settings());
        effects.extend(self.mark_discord_read());
        effects.extend(self.mark_aside_read());
        effects.extend(self.ask_starters());
        if emoji_changed {
            self.emoji_cache_current = false;
            effects.extend(self.prefetch_emoji());
        }
        effects.extend(self.prefetch_gifs());
        effects.extend(self.prefetch_server_icons());
        effects.extend(self.load_sticker_packs());
        if stickers_changed {
            if self.state.stickers.open {
                self.follow_sticker_server();
            }
            effects.extend(self.prefetch_stickers());
        }
        effects.extend(self.ask_activity());
        effects.extend(self.ask_account_profile());
        effects.extend(self.name_account());
        effects
    }

    #[cfg(feature = "discord")]
    fn prefetch_server_icons(&mut self) -> Option<Effect> {
        let prefetched = &mut self.server_icons_prefetched;
        let icons: Vec<String> = self
            .discord
            .as_ref()?
            .servers
            .iter()
            .filter_map(|server| server.icon.as_ref())
            .filter_map(|url| {
                if url.is_empty() || prefetched.contains(url) {
                    return None;
                }
                prefetched.insert(url.clone());
                (!selixyyap_discord::cache::picture_is_kept(url)).then(|| url.clone())
            })
            .collect();
        (!icons.is_empty()).then_some(Effect::Backend(Command::Discord(
            DiscordCommand::PrefetchPictures(icons),
        )))
    }

    #[cfg(feature = "discord")]
    fn prefetch_emoji(&mut self) -> Vec<Effect> {
        self.cache_emoji_pictures()
    }

    pub(super) fn forget_discord(&mut self) -> Vec<Effect> {
        #[cfg(feature = "discord")]
        {
            self.discord = None;
            self.discord_index = discord::Index::default();
            self.emoji_prefetched.clear();
            self.emoji_cache_current = false;
        }
        self.state.discord_linked = false;
        self.state.discord_online = false;
        self.state.discord_user = None;
        self.state.account_profile = None;
        self.state.account_profile_asked = false;
        self.state.discord_friends = Arc::default();
        self.state.discord_blocked.clear();
        self.state.discord_ignored = Arc::default();
        self.forget_activity_feed();
        #[cfg(feature = "discord")]
        {
            self.state.discord_names = None;
        }
        self.state.person_dialog = None;
        self.state.server_settings = None;
        self.state.channel_settings = None;
        self.state.browse = None;
        self.state.mfa.clear();
        self.state.friends.clear();
        self.state.friend_requests.clear();
        self.state.people_changed();
        self.state.custom_status = None;
        self.state.discord_show_game = false;
        self.state.discord_display = Default::default();
        self.state.discord_display_sent = Default::default();
        self.state.stream_previews_disabled = false;
        #[cfg(feature = "discord")]
        {
            self.state.client_theme_shown = None;
            self.state.discord_standard_theme = None;
            self.state.discord_standard_pending = None;
        }
        self.state.discord_developer_mode = None;
        self.state.account_devices = None;
        self.state.account_standing = None;
        self.state.account_emails.clear();
        self.state.account_adult = false;
        self.state.discord_playing = None;
        self.state.discord_activities = Default::default();
        self.state.join_sounds.clear();
        self.state.sound_catalog = None;
        self.show_lists()
    }
}
