use selixyyap_core::chat::ChatRoom;
use selixyyap_gpui_kit::Icon;
use selixyyap_nav::{RoomAccess, RoomSign, room_sign};

pub(crate) fn room_icon(room: &ChatRoom) -> Icon {
    let (sign, access) = room_sign(room);
    let (plain, private, warning) = match sign {
        RoomSign::Locked => return Icon::Lock,
        RoomSign::Direct => return Icon::MessageCircle,
        RoomSign::Thread => return Icon::Thread,
        RoomSign::Rules => return Icon::Rules,
        RoomSign::Stage => (Icon::Stage, Icon::StageLock, Icon::Stage),
        RoomSign::Voice => (Icon::Volume2, Icon::Volume2Lock, Icon::Volume2Warning),
        RoomSign::Media => (Icon::Image, Icon::ImageLock, Icon::ImageWarning),
        RoomSign::Forum => (
            Icon::MessageSquareText,
            Icon::MessageSquareTextLock,
            Icon::MessageSquareTextWarning,
        ),
        RoomSign::Announcement => (Icon::Megaphone, Icon::MegaphoneLock, Icon::MegaphoneWarning),
        RoomSign::Text => (Icon::Hash, Icon::HashLock, Icon::HashWarning),
    };
    match access {
        RoomAccess::AgeRestricted => warning,
        RoomAccess::Private => private,
        RoomAccess::Open => plain,
    }
}
