use selixyyap_i18n::i18n::tr;
use selixyyap_model::chat::{Reaction, Reply};

use super::{
    preview_scene::{YOU, in_voice, name_color, presence, scene, shown_name},
    *,
};

impl Application {
    pub(super) fn start_preview(&mut self) -> Vec<Effect> {
        if self.state.busy || self.state.account.is_some() || self.state.preview {
            return vec![];
        }
        self.state.preview = true;
        self.state.servers = [
            ChatServer {
                id: "friends".into(),
                name: tr("preview.server.friends").into(),
                channels: vec![
                    "general".into(),
                    "games".into(),
                    "weekend".into(),
                    "lounge".into(),
                ],
                discord: false,
                muted: false,
                unavailable: false,
                icon: None,
                folder: None,
                hide_muted: false,
                community: false,
                pinned: Vec::new(),
                ..Default::default()
            },
            ChatServer {
                id: "coop".into(),
                name: tr("preview.server.coop").into(),
                channels: vec![
                    "announcements".into(),
                    "looking-for-group".into(),
                    "party-voice".into(),
                ],
                discord: false,
                muted: false,
                unavailable: false,
                icon: None,
                folder: None,
                hide_muted: false,
                community: false,
                pinned: Vec::new(),
                ..Default::default()
            },
        ]
        .into_iter()
        .map(Arc::new)
        .collect();
        self.state.navigation = Navigation::Server("friends".into());
        self.state.rooms = [
            preview_room("general", tr("preview.channel.general"), false, 4),
            ChatRoom {
                unread: 2,
                ..preview_room("games", tr("preview.channel.games"), false, 4)
            },
            ChatRoom {
                unread: 1,
                mentions: 1,
                ..preview_room("weekend", tr("preview.channel.weekend"), false, 4)
            },
            preview_room(
                "announcements",
                tr("preview.channel.announcements"),
                false,
                3,
            ),
            preview_room(
                "looking-for-group",
                tr("preview.channel.looking_for_group"),
                false,
                3,
            ),
            ChatRoom {
                thread_owner: None,
                voice: true,
                people: in_voice(&["Sam", "Riley"]),
                ..preview_room("lounge", tr("preview.channel.lounge"), false, 4)
            },
            ChatRoom {
                thread_owner: None,
                voice: true,
                ..preview_room("party-voice", tr("preview.channel.party"), false, 3)
            },
            ChatRoom {
                presence: Some(presence("Sam")),
                ..preview_room("sam", "Sam", true, 2)
            },
            ChatRoom {
                presence: Some(presence("Riley")),
                unread: 1,
                ..preview_room("riley", "Riley", true, 2)
            },
            preview_room("party", tr("preview.group.friday"), true, 3),
        ]
        .into_iter()
        .map(Arc::new)
        .collect();
        self.state.list_changes = self.state.list_changes.wrapping_add(1);
        for (room, lines) in scene() {
            let messages = sample_messages(room, &lines);
            self.samples.insert(room.into(), messages);
        }
        self.select("general".into())
    }

    pub fn preview_devices(&mut self, devices: Result<voice::Devices, String>) {
        if !self.state.preview {
            return;
        }
        match devices {
            Ok(devices) => {
                self.state.voice.microphones = devices.microphones;
                self.state.voice.speakers = devices.speakers;
                self.state.voice.cameras = devices.cameras;
            }
            Err(error) => self.state.voice.error = Some(error),
        }
    }

    pub(super) fn preview_voice(&self) -> voice::State {
        let voice = &self.state.voice;
        voice::State {
            microphones: voice.microphones.clone(),
            speakers: voice.speakers.clone(),
            cameras: voice.cameras.clone(),
            microphone: voice.microphone.clone(),
            speaker: voice.speaker.clone(),
            camera: voice.camera.clone(),
            ..Default::default()
        }
    }
}

fn sample_messages(room: &str, lines: &[preview_scene::Line]) -> Vec<Arc<ChatMessage>> {
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let own = line.author == YOU;
            let reply = line.reply.map(|at| Reply {
                author: shown_name(lines[at].author).into(),
                avatar: None,
                body: lines[at].body.into(),
                item: Some(format!("{room}-{at}")),
                color: name_color(lines[at].author),
                tag: None,
            });
            Arc::new(ChatMessage {
                id: format!("{room}-{i}"),
                item: format!("{room}-{i}"),
                author: shown_name(line.author).into(),
                sender: shown_name(line.author).into(),
                color: name_color(line.author),
                attachments: line
                    .picture
                    .then(preview_picture::landscape)
                    .into_iter()
                    .collect(),
                formatted: has_markdown(line.body),
                body: line.body.into(),
                time: format!("19:{:02}", 20 + i),
                own,
                can_edit: own,
                can_delete: own,
                reply,
                reactions: line
                    .reactions
                    .iter()
                    .map(|&(key, count, mine)| Reaction {
                        key: key.into(),
                        count,
                        mine,
                    })
                    .collect(),
                poll: line.poll.clone(),
                ..sample_actions()
            })
        })
        .collect()
}

pub(super) fn preview_room(id: &str, name: &str, direct: bool, members: u64) -> ChatRoom {
    ChatRoom {
        thread_owner: None,
        id: id.into(),
        network: Network::of(id),
        capabilities: Network::of(id).capabilities(),
        name: name.into(),
        direct,
        voice: false,
        encrypted: true,
        members,
        unread: 0,
        mentions: 0,
        muted: false,
        last_read: None,
        locked: false,
        join_locked: false,
        read_only: false,
        reacts: Reacts::Any,
        slowed: false,
        timed_out_until: None,
        category: String::new(),
        category_id: None,
        request: false,
        person: (direct && members <= 2).then(|| format!("@{id}:preview.local")),
        people: vec![],
        ringing: vec![],
        incoming: false,
        avatar: None,
        decoration: None,
        nameplate: None,
        style: None,
        upload_limit: 50 * 1024 * 1024,
        presence: None,
        activity: None,
        activities: Default::default(),
        parent: None,
        forum: false,
        mark: Default::default(),
        unlisted: false,
        tag: None,
        official: false,
        empty: false,
        preview: None,
        voice_started: None,
        last_activity: None,
        group: Default::default(),
    }
}

pub(super) fn preview_members(room: &str) -> Vec<ChatMember> {
    use Role::{Admin, Member, Moderator};
    let people: &[(&'static str, Role)] = match room {
        "announcements" | "looking-for-group" => {
            &[("Riley", Admin), ("Sam", Member), (YOU, Member)]
        }
        "party" => &[("Riley", Member), ("Sam", Member), (YOU, Member)],
        "sam" => &[("Sam", Member), (YOU, Member)],
        "riley" => &[("Riley", Member), (YOU, Member)],
        _ => &[
            (YOU, Admin),
            ("Sam", Moderator),
            ("Riley", Member),
            ("Morgan", Member),
        ],
    };
    let mut members: Vec<_> = people
        .iter()
        .map(|&(name, role)| ChatMember {
            bot: false,
            verified_app: false,
            id: format!("@{}:preview.local", name.to_lowercase()),
            name: shown_name(name).into(),
            username: None,
            role,
            avatar: None,
            decoration: None,
            nameplate: None,
            style: None,
            group: None,
            presence: Some(presence(name)),
            color: name_color(name),
            activity: None,
            activities: Default::default(),
            roles: Default::default(),
            timed_out_until: None,
            tag: None,
            group_icon: None,
            role_icon: None,
            boosting_since: None,
        })
        .collect();
    chat::sort_members(&mut members);
    members
}

pub(super) fn sample_actions() -> ChatMessage {
    ChatMessage {
        can_reply: true,
        can_edit: true,
        can_delete: true,
        can_react: true,
        can_forward: true,
        can_pin: true,
        ..Default::default()
    }
}
