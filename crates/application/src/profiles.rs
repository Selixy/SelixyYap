use super::*;
use selixyyap_model::chat::{ProfileWidget, Wishlist};

const ACCOUNT_CARD_TOGGLE: std::time::Duration = std::time::Duration::from_millis(400);

impl Application {
    pub(super) fn show_profile(&mut self, user: String, large: bool) -> Vec<Effect> {
        let (Some(room), Some(member)) = (self.state.selected_room(), self.state.person(&user))
        else {
            let effects = self.show_friend_profile(user.clone(), large);
            if self
                .state
                .profile
                .as_ref()
                .is_some_and(|view| view.profile.id == user)
            {
                return effects;
            }
            return self.show_linked_discord_profile(user, large);
        };
        let member = &member;
        let discord = room.network == Network::Discord;
        let role = match member.role {
            Role::Admin => Some("Admin"),
            Role::Moderator => Some("Moderator"),
            Role::Member => None,
        };
        let profile = Profile {
            id: member.id.clone(),
            name: member.name.clone(),
            handle: if discord {
                String::new()
            } else if room.network.is_bridged() {
                member.username.clone().unwrap_or_default()
            } else {
                member.id.clone()
            },
            avatar: member.avatar.clone(),
            decoration: member.decoration.clone(),
            style: member.style.clone(),
            color: member.color,
            presence: member.presence,
            activity: member.activity.clone(),
            activities: member.activities.clone(),
            roles: role
                .filter(|_| !discord)
                .map(|name| ProfileRole {
                    name: name.into(),
                    color: None,
                })
                .into_iter()
                .collect(),
            ..Default::default()
        };
        let room = room.id.clone();
        self.open_profile(room, profile, large)
    }

    fn show_linked_discord_profile(&mut self, user: String, large: bool) -> Vec<Effect> {
        if !self.state.discord_online
            || user.is_empty()
            || !user.bytes().all(|byte| byte.is_ascii_digit())
        {
            return vec![];
        }
        let room = self
            .state
            .selected_room()
            .filter(|room| room.network == Network::Discord)
            .map(|room| room.id.clone())
            .or_else(|| {
                self.state
                    .rooms
                    .iter()
                    .find(|room| room.network == Network::Discord && room.direct)
                    .map(|room| room.id.clone())
            })
            .or_else(|| {
                self.state
                    .rooms
                    .iter()
                    .find(|room| room.network == Network::Discord)
                    .map(|room| room.id.clone())
            });
        let Some(room) = room else {
            return vec![];
        };
        self.open_profile(
            room,
            Profile {
                id: user.clone(),
                name: user,
                ..Default::default()
            },
            large,
        )
    }

    pub(super) fn show_dm_profile(&mut self, id: String) -> Vec<Effect> {
        let Some((room, person)) = self
            .state
            .rooms
            .iter()
            .filter(|room| room.id == id)
            .find_map(|room| Some((room, room.person.clone()?)))
        else {
            return vec![];
        };
        let profile = dm_profile(room, person);
        self.open_profile(id, profile, true)
    }

    pub(super) fn open_account_card(&mut self) -> Vec<Effect> {
        if self.state.profile.as_ref().is_some_and(|view| view.account)
            || self
                .account_card_closed
                .is_some_and(|closed| closed.elapsed() < ACCOUNT_CARD_TOGGLE)
        {
            self.state.profile = None;
            return vec![];
        }
        let Some(user) = self
            .state
            .discord_user
            .clone()
            .filter(|_| !self.state.preview)
        else {
            return vec![];
        };
        let mut profile = self
            .state
            .account_profile
            .as_deref()
            .cloned()
            .unwrap_or_else(|| Profile {
                id: user,
                ..Default::default()
            });
        profile.presence = self.state.account_presence();
        if profile.activity.is_none() {
            profile.activity = self.state.custom_status.as_ref().map(custom_line);
        }
        let room = selixyyap_protocol_discord::discord::room_id(
            selixyyap_protocol_discord::discord::DM_GUILD,
            "0",
        );
        let effects = self.open_profile(room, profile, false);
        if let Some(view) = self.state.profile.as_mut() {
            Arc::make_mut(view).account = true;
        }
        effects.into_iter().chain(self.ask_open_tabs()).collect()
    }

    pub(super) fn show_friend_profile(&mut self, user: String, large: bool) -> Vec<Effect> {
        let listed = self
            .state
            .profile
            .iter()
            .chain(&self.state.panel_profile)
            .flat_map(|view| &view.profile.friends)
            .find(|friend| friend.id == user);
        let friend = self.state.friends.iter().find(|friend| friend.id == user);
        let Some(name) = friend
            .map(|friend| &friend.name)
            .or(listed.map(|listed| &listed.name))
        else {
            return vec![];
        };
        let profile = Profile {
            id: user.clone(),
            name: name.clone(),
            avatar: friend
                .and_then(|friend| friend.avatar.clone())
                .or_else(|| listed.and_then(|listed| listed.avatar.clone())),
            presence: friend.and_then(|friend| friend.presence),
            activity: friend.and_then(|friend| friend.activity.clone()),
            activities: friend
                .map(|friend| friend.activities.clone())
                .unwrap_or_default(),
            ..Default::default()
        };
        let room = self
            .state
            .rooms
            .iter()
            .find(|room| room.direct && room.person.as_ref() == Some(&user))
            .map(|room| room.id.clone())
            .or_else(|| self.state.selected.clone());
        let Some(room) = room else {
            return vec![];
        };
        self.open_profile(room, profile, large)
    }

    pub(super) fn show_role(&mut self, role: String) -> Vec<Effect> {
        let Some(room) = self.state.selected.clone() else {
            return vec![];
        };
        let name = self
            .state
            .messages
            .iter()
            .flat_map(|message| &message.mentions)
            .find(|mention| mention.target == Target::Role(role.clone()))
            .map(|mention| mention.text.trim_start_matches('@').to_owned())
            .unwrap_or_default();
        self.state.role = Some(RoleView {
            id: role.clone(),
            name,
            color: None,
            members: None,
        });
        if self.state.preview || Network::of(&room) != Network::Discord {
            return vec![];
        }
        vec![Effect::Backend(Command::Discord(
            DiscordCommand::RoleMembers { room, role },
        ))]
    }

    pub(super) fn open_profile(
        &mut self,
        room: String,
        profile: Profile,
        large: bool,
    ) -> Vec<Effect> {
        let fetch = Network::of(&room) == Network::Discord && !self.state.preview;
        let user = profile.id.clone();
        let server = selixyyap_protocol_discord::discord::parse_room(&room)
            .is_some_and(|(guild, _)| guild != selixyyap_protocol_discord::discord::DM_GUILD);
        self.state.profile = Some(Arc::new(ProfileView {
            profile,
            server,
            large,
            loading: fetch,
            kept: false,
            note: None,
            ..Default::default()
        }));
        if fetch {
            vec![Effect::Backend(Command::Discord(DiscordCommand::Profile {
                room,
                user,
                effect: self.state.cosmetics.effects,
                frame: self.state.cosmetics.frames,
            }))]
        } else {
            vec![]
        }
    }

    pub(super) fn show_fetched_profile(
        &mut self,
        user: String,
        result: Result<Profile, String>,
    ) -> Vec<Effect> {
        if let Ok(profile) = &result {
            self.keep_own_profile(&user, profile);
        }
        for view in self.loading_profiles(&user) {
            view.loading = false;
            match &result {
                Ok(profile) => fill_profile(view, profile),
                Err(_) if view.kept => {}
                Err(_) => {
                    view.note = Some("Discord didn't share the rest of this profile.".into());
                }
            }
            view.kept = false;
        }
        let mut effects = self.ask_panel_board();
        effects.extend(self.ask_open_tabs());
        effects
    }

    fn ask_panel_board(&mut self) -> Vec<Effect> {
        let preview = self.state.preview;
        let Some(view) = self
            .state
            .panel_profile
            .as_mut()
            .filter(|view| !preview && !view.loading && !view.profile.board_asked)
            .filter(|view| !view.profile.id.starts_with('@'))
            .filter(|view| names_games(&view.profile.widgets))
            .map(Arc::make_mut)
        else {
            return vec![];
        };
        view.profile.board_asked = true;
        vec![Effect::Backend(Command::Discord(DiscordCommand::ProfileBoard {
            user: view.profile.id.clone(),
            widgets: view.profile.widgets.clone(),
        }))]
    }

    pub(super) fn show_kept_profile(&mut self, user: String, profile: Profile) -> Vec<Effect> {
        self.keep_own_profile(&user, &profile);
        for view in self.loading_profiles(&user) {
            fill_profile(view, &profile);
            view.kept = true;
        }
        self.ask_open_tabs()
    }

    pub(super) fn ask_account_profile(&mut self) -> Vec<Effect> {
        if self.state.account_profile.is_some() || self.state.account_profile_asked {
            return vec![];
        }
        let effects = self.load_own_profile();
        self.state.account_profile_asked = !effects.is_empty();
        effects
    }

    pub(super) fn load_own_profile(&self) -> Vec<Effect> {
        let Some(user) = self
            .state
            .discord_user
            .clone()
            .filter(|_| !self.state.preview)
        else {
            return vec![];
        };
        let room = selixyyap_protocol_discord::discord::room_id(selixyyap_protocol_discord::discord::DM_GUILD, "0");
        vec![Effect::Backend(Command::Discord(DiscordCommand::Profile {
            room,
            user,
            effect: self.state.cosmetics.effects,
            frame: false,
        }))]
    }

    fn keep_own_profile(&mut self, user: &str, profile: &Profile) {
        if self.state.discord_user.as_deref() == Some(user) && profile.joined.is_none() {
            self.state.account_profile = Some(Arc::new(profile.clone()));
        }
    }

    pub(super) fn open_profile_tab(&mut self, tab: ProfileTab) -> Vec<Effect> {
        let Some(view) = self
            .state
            .profile
            .as_mut()
            .filter(|view| view.large)
            .map(Arc::make_mut)
        else {
            return vec![];
        };
        match tab {
            ProfileTab::Board => view.board_open = true,
            ProfileTab::Activity => view.activity_open = true,
            ProfileTab::Wishlist => view.wishlist_open = true,
        }
        self.ask_open_tabs()
    }

    fn ask_open_tabs(&mut self) -> Vec<Effect> {
        let preview = self.state.preview;
        let Some(view) = self
            .state
            .profile
            .as_mut()
            .map(Arc::make_mut)
        else {
            return vec![];
        };
        let mut effects = vec![];
        let profile = &mut view.profile;
        if preview || profile.id.starts_with('@') {
            return effects;
        }
        if view.activity_open && !profile.recent_asked && !view.loading {
            profile.recent_asked = true;
            effects.push(Effect::Backend(Command::Discord(
                DiscordCommand::ProfileRecent {
                    user: profile.id.clone(),
                },
            )));
        }
        let board_shown = view.board_open || view.account || !view.large;
        if board_shown && !profile.board_asked && names_games(&profile.widgets) {
            profile.board_asked = true;
            effects.push(Effect::Backend(Command::Discord(
                DiscordCommand::ProfileBoard {
                    user: profile.id.clone(),
                    widgets: profile.widgets.clone(),
                },
            )));
        }
        let public = profile
            .wishlist_place
            .as_ref()
            .is_some_and(|place| !place.private);
        let wanted = match profile.wishlist {
            Wishlist::Unasked => view.wishlist_open || view.large && public,
            Wishlist::Failed => view.wishlist_open,
            _ => false,
        };
        if wanted {
            match &profile.wishlist_place {
                Some(place) => {
                    let id = place.id.clone();
                    profile.wishlist = Wishlist::Loading;
                    effects.push(Effect::Backend(Command::Discord(
                        DiscordCommand::Wishlist { id },
                    )));
                }
                None if view.loading => {}
                None => profile.wishlist = Wishlist::Loaded(Vec::new()),
            }
        }
        effects
    }

    pub(super) fn profile_wishlist_loaded(&mut self, id: &str, wishlist: &Wishlist) {
        if let Some(view) = self.state.profile.as_mut().map(Arc::make_mut)
            && view
                .profile
                .wishlist_place
                .as_ref()
                .is_some_and(|place| place.id == id)
            && view.profile.wishlist == Wishlist::Loading
        {
            view.profile.wishlist = wishlist.clone();
        }
    }

    pub(super) fn profile_recent_came(&mut self, user: &str, recent: Vec<chat::RecentActivity>) {
        if let Some(view) = self
            .state
            .profile
            .as_mut()
            .filter(|view| view.profile.id == user)
            .map(Arc::make_mut)
        {
            view.profile.recent = recent;
            view.profile.recent_came = true;
        }
    }

    pub(super) fn profile_board_named(&mut self, user: &str, widgets: Vec<ProfileWidget>) {
        self.state.profile_editor_changed();
        let editor = self
            .state
            .profile_editor
            .as_mut()
            .and_then(|editor| editor.profile.as_mut())
            .map(|profile| &mut profile.fallback);
        let views = [&mut self.state.profile, &mut self.state.panel_profile]
            .into_iter()
            .filter_map(Option::as_mut)
            .filter(|view| view.profile.id == user && view.profile.board_asked)
            .map(|view| &mut Arc::make_mut(view).profile);
        for profile in views
            .chain(editor)
            .filter(|profile| profile.id == user && profile.board_asked)
        {
            profile.widgets.clone_from(&widgets);
            profile.board_named = true;
        }
    }

    pub(super) fn show_badge_levels(&mut self, user: &str, badges: Vec<selixyyap_model::chat::ProfileBadge>) {
        for view in [&mut self.state.profile, &mut self.state.panel_profile]
            .into_iter()
            .filter_map(Option::as_mut)
            .filter(|view| view.profile.id == user && !view.loading)
            .map(Arc::make_mut)
        {
            view.profile.badges.clone_from(&badges);
        }
    }

    pub(super) fn show_profile_frame(
        &mut self,
        user: &str,
        frame: &Arc<selixyyap_model::chat::ProfileFrame>,
    ) {
        for view in [&mut self.state.profile, &mut self.state.panel_profile]
            .into_iter()
            .filter_map(Option::as_mut)
            .filter(|view| view.profile.id == user && !view.loading)
            .map(Arc::make_mut)
        {
            view.profile.frame = Some(frame.clone());
        }
    }

    pub(super) fn show_profile_theme(&mut self, user: &str, theme: [u32; 2]) {
        for view in [&mut self.state.profile, &mut self.state.panel_profile]
            .into_iter()
            .filter_map(Option::as_mut)
            .filter(|view| view.profile.id == user && view.profile.theme.is_none())
            .map(Arc::make_mut)
        {
            view.profile.theme = Some(theme);
        }
    }

    pub(super) fn save_note(&mut self, user: String, note: String) -> Vec<Effect> {
        if self.state.discord_user.is_none() || user.starts_with('@') {
            return vec![];
        }
        let note = note.trim().to_owned();
        for view in [&mut self.state.profile, &mut self.state.panel_profile]
            .into_iter()
            .flatten()
            .filter(|view| view.profile.id == user && view.profile.note != note)
            .map(Arc::make_mut)
        {
            view.profile.note.clone_from(&note);
        }
        vec![Effect::Backend(Command::Discord(DiscordCommand::SetNote {
            user,
            note,
        }))]
    }

    fn loading_profiles(&mut self, user: &str) -> impl Iterator<Item = &mut ProfileView> {
        [&mut self.state.profile, &mut self.state.panel_profile]
            .into_iter()
            .filter_map(Option::as_mut)
            .filter(move |view| view.profile.id == user && view.loading)
            .map(Arc::make_mut)
    }
}

pub(super) fn names_games(widgets: &[ProfileWidget]) -> bool {
    widgets
        .iter()
        .any(|widget| !widget.games.is_empty() || widget.application.is_some())
}

fn fill_profile(view: &mut ProfileView, profile: &Profile) {
    let note = std::mem::take(&mut view.profile.note);
    let same_place = view.profile.wishlist_place == profile.wishlist_place;
    let same_board = same_board(&view.profile, profile);
    let mut filled = Profile {
        note: if profile.note.is_empty() {
            note
        } else {
            profile.note.clone()
        },
        presence: profile.presence.or(view.profile.presence),
        activity: profile.activity.clone().or(view.profile.activity.take()),
        activities: std::mem::take(&mut view.profile.activities),
        ..profile.clone()
    };
    filled.recent = std::mem::take(&mut view.profile.recent);
    filled.recent_asked = view.profile.recent_asked;
    filled.recent_came = view.profile.recent_came;
    if same_place {
        filled.wishlist = std::mem::take(&mut view.profile.wishlist);
    }
    if same_board {
        keep_board(&mut filled, &mut view.profile);
    }
    view.profile = filled;
}

pub(super) fn same_board(old: &Profile, new: &Profile) -> bool {
    let game_ids = |widgets: &[ProfileWidget]| -> Vec<String> {
        widgets
            .iter()
            .flat_map(|widget| &widget.games)
            .map(|game| game.id.clone())
            .collect()
    };
    old.board_asked
        && old.widgets.len() == new.widgets.len()
        && game_ids(&old.widgets) == game_ids(&new.widgets)
}

pub(super) fn keep_board(new: &mut Profile, old: &mut Profile) {
    new.widgets = std::mem::take(&mut old.widgets);
    new.board_asked = old.board_asked;
    new.board_named = old.board_named;
}

pub(super) fn dm_profile(room: &ChatRoom, person: String) -> Profile {
    Profile {
        name: room.name.clone(),
        handle: if room.network == Network::Discord || room.network.is_bridged() {
            String::new()
        } else {
            person.clone()
        },
        avatar: room.avatar.clone(),
        decoration: room.decoration.clone(),
        style: room.style.clone(),
        presence: room.presence,
        activity: room.activity.clone(),
        activities: room.activities.clone(),
        id: person,
        ..Default::default()
    }
}

fn custom_line(custom: &chat::CustomStatus) -> String {
    let emoji = match (&custom.emoji, &custom.emoji_id) {
        (name, Some(id)) => Some(format!("<:{}:{id}>", name.as_deref().unwrap_or("emoji"))),
        (Some(name), None) => Some(name.clone()),
        (None, None) => None,
    };
    [emoji.as_deref(), Some(custom.text.as_str())]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
