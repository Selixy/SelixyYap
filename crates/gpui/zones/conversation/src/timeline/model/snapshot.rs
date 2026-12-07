use selixyyap_core::{
    application::{AppState, Compose},
    network::Network,
};
use selixyyap_gpui_kit::Icon;

use super::{Edge, guild::guild_name};
use crate::conversation::common::room_icon;

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Intro {
    pub name: String,
    pub direct: bool,
    pub thread: bool,
    pub owner: Option<String>,
    pub icon: Option<Icon>,
    pub bridged: bool,
    pub avatar: Option<String>,
    pub unavailable: Option<Network>,
    pub guild: Option<String>,
}

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Marks {
    pub room: Option<String>,
    pub first_unread: Option<String>,
    pub seen: Option<String>,
    pub reply: Option<String>,
    pub edit: Option<String>,
    pub ready: bool,
    pub history_start: bool,
    pub loading_history: bool,
    pub history_failed: bool,
    pub detached: bool,
    pub caught_up: bool,
    pub loading_later: bool,
    pub later_failed: bool,
    pub failure: Option<String>,
    pub intro: Intro,
}

fn text_room(state: &AppState) -> Option<String> {
    let room = state.selected_room().filter(|room| !room.forum)?;
    state.shows_text().then(|| room.id.clone())
}

impl Marks {
    pub(crate) fn of(state: &AppState) -> Self {
        let reply = state
            .compose()
            .map(|Compose::Reply { item, .. }| item.clone());
        Self {
            room: text_room(state),
            first_unread: state.first_unread.clone(),
            seen: state.seen.clone(),
            reply,
            edit: state.edit().map(|edit| edit.item.clone()),
            ready: state.room_ready,
            history_start: state.history_start,
            loading_history: state.loading_history,
            history_failed: state.history_failed,
            detached: state.detached,
            caught_up: state.caught_up,
            loading_later: state.loading_later,
            later_failed: state.later_failed,
            failure: state.notice.clone().filter(|_| !state.room_ready),
            intro: Intro::of(state),
        }
    }

    pub(crate) fn above(&self) -> Option<Edge> {
        self.ready.then(|| {
            if self.history_start {
                Edge::Start
            } else {
                Edge::loading(self.loading_history, self.history_failed)
            }
        })
    }

    pub(crate) fn below(&self) -> Option<Edge> {
        (self.ready && self.detached).then(|| Edge::loading(self.loading_later, self.later_failed))
    }
}

impl Intro {
    fn of(state: &AppState) -> Self {
        let Some(room) = state.selected_room() else {
            return Self::default();
        };
        Self {
            name: room.name.clone(),
            direct: room.direct,
            thread: room.parent.is_some(),
            owner: room.thread_owner.as_ref().map(|owner| owner.name.clone()),
            icon: Some(room_icon(room)),
            bridged: room.network.is_bridged(),
            avatar: room.avatar.clone(),
            unavailable: state.history_unavailable.then_some(room.network),
            guild: guild_name(state, room),
        }
    }
}
