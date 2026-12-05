use selixyyap_core::{application::AppState, chat::ChatRoom};
use selixyyap_nav::{DirectStatus, direct_presence, direct_status};

use crate::sidebar::model::Direct;

fn status(room: &ChatRoom) -> Option<String> {
    match direct_status(room)? {
        DirectStatus::Members(members) => Some(members),
        DirectStatus::Activity(activity) => activity.map(str::to_owned),
    }
}

pub(super) fn direct(state: &AppState, room: &ChatRoom) -> Direct {
    let cosmetics = state.cosmetics;
    Direct {
        id: room.id.clone(),
        name: room.name.clone().into(),
        avatar: room.avatar.clone(),
        decoration: cosmetics
            .decoration(room.decoration.as_deref())
            .map(Into::into),
        presence: direct_presence(room),
        status: status(room).map(Into::into),
        activities: room.activities.clone(),
        voice: state
            .voice_place(room)
            .map(|channel| channel.to_owned().into()),
        typing: state.person_typing(room),
        selected: state.selected.as_ref() == Some(&room.id),
        unread: room.unread > 0,
        muted: room.muted,
        mentions: room.mentions,
        call: !room.people.is_empty(),
        official: room.official,
        tag: cosmetics.tag(room.tag.as_ref()).cloned(),
        style: cosmetics.style(room.style.as_deref()).cloned(),
        nameplate: room.nameplate.clone().filter(|_| !state.hide_nameplates),
    }
}
