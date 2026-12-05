// Le signe d'un salon, que chaque fenêtre remplace par son icône.

use selixyyap_core::chat::{ChatRoom, MarkKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomSign {
    Locked,
    Direct,
    Thread,
    Rules,
    Stage,
    Voice,
    Media,
    Forum,
    Announcement,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomAccess {
    Open,
    Private,
    AgeRestricted,
}

fn kind(room: &ChatRoom) -> RoomSign {
    match room.mark.kind {
        MarkKind::Rules => RoomSign::Rules,
        MarkKind::Stage => RoomSign::Stage,
        _ if room.voice => RoomSign::Voice,
        MarkKind::Media => RoomSign::Media,
        _ if room.forum => RoomSign::Forum,
        MarkKind::Announcement => RoomSign::Announcement,
        MarkKind::Plain => RoomSign::Text,
    }
}

fn access(room: &ChatRoom) -> RoomAccess {
    if room.mark.age_restricted {
        RoomAccess::AgeRestricted
    } else if room.mark.private {
        RoomAccess::Private
    } else {
        RoomAccess::Open
    }
}

pub fn room_sign(room: &ChatRoom) -> (RoomSign, RoomAccess) {
    let sign = if room.locked {
        RoomSign::Locked
    } else if room.direct {
        RoomSign::Direct
    } else if room.parent.is_some() {
        RoomSign::Thread
    } else {
        kind(room)
    };
    (sign, access(room))
}
