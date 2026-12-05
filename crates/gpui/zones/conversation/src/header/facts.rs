use std::sync::Arc;

use selixyyap_core::{
    application::{AppState, MenuChoice},
    chat::{ChatMember, ChatRoom, Presence, Topic},
    mention,
};
use selixyyap_gpui_kit::Icon;
use selixyyap_markdown::Body;

use crate::conversation::common::room_icon;

#[derive(Clone, PartialEq)]
pub(super) struct Facts {
    pub room: String,
    pub name: String,
    pub direct: bool,
    pub person: Option<String>,
    pub avatar: Option<String>,
    pub presence: Option<Presence>,
    pub icon: Icon,
    pub parent: Option<String>,
    pub topic: Option<Arc<Topic>>,
    pub status: Option<String>,
    pub pins: Option<bool>,
    pub threads: Option<bool>,
    pub bell: bool,
    pub call: Option<(bool, bool, bool)>,
    pub members: bool,
    pub profile: Option<bool>,
    pub search: Option<String>,
    pub people: Option<Arc<Vec<ChatMember>>>,
}

impl Facts {
    pub(super) fn of(state: &AppState) -> Option<Self> {
        let room = state.selected_room()?;
        let pins = state
            .conversation_that(|can| can.pins)
            .filter(|room| !room.forum)
            .map(|_| state.pins.is_some());
        Some(Self {
            room: room.id.clone(),
            name: room.name.clone(),
            direct: room.direct,
            person: room.person.clone(),
            avatar: room.avatar.clone(),
            presence: room.presence,
            icon: room_icon(room),
            parent: room
                .parent
                .as_ref()
                .and_then(|id| state.rooms.iter().find(|known| &known.id == id))
                .map(|parent| parent.name.clone()),
            topic: state.topic.clone().filter(|_| !room.forum),
            status: room
                .activity
                .as_deref()
                .filter(|_| state.one_to_one_of(room))
                .map(str::to_owned)
                .filter(|words| !words.is_empty()),
            pins,
            call: room.direct.then(|| {
                (
                    state.voice.room.as_deref() == Some(room.id.as_str()),
                    !room.people.is_empty(),
                    state.can_join_voice(&room.id),
                )
            }),
            bell: state
                .menu_choices(&room.id)
                .contains(&MenuChoice::ChannelNotifications),
            threads: state
                .threads_channel()
                .map(|_| state.thread_list().is_some()),
            members: state.lists_members(),
            profile: state.one_to_one().map(|_| state.profile_panel),
            search: place_name(state, room),
            people: state
                .members
                .as_ref()
                .and_then(|members| members.as_ref().ok().cloned()),
        })
    }
}

fn handle(state: &AppState, room: &ChatRoom) -> Option<String> {
    let person = room
        .person
        .as_deref()
        .filter(|_| state.one_to_one_of(room))?;
    state
        .friends
        .iter()
        .find(|friend| friend.id == person)
        .and_then(|friend| friend.username.clone())
}

fn place_name(state: &AppState, room: &ChatRoom) -> Option<String> {
    let place = state.search_place()?;
    let server = state.servers.iter().find(|server| server.id == place);
    let name = || handle(state, room).unwrap_or_else(|| room.name.clone());
    Some(server.map_or_else(name, |server| server.name.clone()))
}

pub(super) fn topic_body(topic: &Topic) -> Arc<Body> {
    let readable = mention::as_typed(&topic.body, &topic.mentions);
    let line = readable.split_whitespace().collect::<Vec<_>>().join(" ");
    Arc::new(selixyyap_chat::text::markdown_body(&line, &topic.emoji))
}
