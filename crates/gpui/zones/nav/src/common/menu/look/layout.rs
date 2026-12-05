// Which entries a menu offers and how Discord's client groups them between separators.
use selixyyap_core::application::{AppState, MenuChoice as C};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Server,
    Header,
    Category,
    Channel,
    Direct,
    Person,
}

pub(crate) type Groups = &'static [&'static [C]];

const SERVER: Groups = &[
    &[C::MarkRead],
    &[C::Invite],
    &[
        C::MuteServer,
        C::UnmuteServer,
        C::ServerNotifications,
        C::ShowAllChannels,
        C::HideMuted,
    ],
    &[C::ServerSettings, C::EditServerProfile, C::ServerPrivacy],
    &[C::CreateChannel, C::CreateCategory, C::CreateEvent],
    &[C::LeaveServer],
    &[C::CopyId],
];

pub(crate) const BELL: Groups = &[&[C::ChannelMute, C::ChannelNotifications]];

const CATEGORY: Groups = &[
    &[C::MarkRead],
    &[C::ChannelMute, C::ChannelNotifications],
    &[C::EditChannel, C::CreateChannel, C::DeleteChannel],
    &[C::CopyId],
];

const CHANNEL: Groups = &[
    &[C::MarkRead],
    &[C::JoinThread, C::LeaveThread],
    &[
        C::Invite,
        C::PinChannel,
        C::UnpinChannel,
        C::AddToChannelList,
        C::RemoveFromChannelList,
        C::CopyLink,
    ],
    &[C::ChannelMute, C::ChannelNotifications],
    &[
        C::EditChannel,
        C::DuplicateChannel,
        C::CreateChannel,
        C::DeleteChannel,
    ],
    &[C::CopyId],
];

const DIRECT: Groups = &[
    &[C::MarkRead],
    &[C::Profile, C::Call, C::CloseDm],
    &[
        C::InviteToServer,
        C::Unfriend,
        C::Ignore,
        C::Unignore,
        C::Unblock,
    ],
    &[C::Mute, C::Unmute],
    &[C::CopyId],
];

const PERSON: Groups = &[
    &[C::Profile, C::Mention, C::Message],
    &[
        C::AddFriend,
        C::AcceptFriend,
        C::CancelFriendRequest,
        C::Unfriend,
        C::Ignore,
        C::Unignore,
    ],
    &[C::Block, C::Unblock],
    &[C::AddNote],
    &[C::AddNickname, C::EditNickname, C::ServerNickname],
    &[C::Roles],
    &[C::Timeout, C::RemoveTimeout, C::Kick, C::Ban],
    &[C::TransferOwnership],
    &[C::CopyId],
];

pub(crate) fn scope(state: &AppState, place: &str, header: bool) -> Scope {
    if header {
        Scope::Header
    } else if state.servers.iter().any(|server| server.id == place) {
        Scope::Server
    } else if state.is_category(place) {
        Scope::Category
    } else if state
        .rooms
        .iter()
        .any(|room| room.id == place && room.direct)
    {
        Scope::Direct
    } else {
        Scope::Channel
    }
}

pub(crate) fn groups(scope: Scope) -> Option<Groups> {
    match scope {
        Scope::Server => Some(SERVER),
        Scope::Header => None,
        Scope::Category => Some(CATEGORY),
        Scope::Channel => Some(CHANNEL),
        Scope::Direct => Some(DIRECT),
        Scope::Person => Some(PERSON),
    }
}

pub(crate) fn danger(choice: C) -> bool {
    matches!(
        choice,
        C::DeleteChannel
            | C::LeaveServer
            | C::LeaveGroup
            | C::LeaveCommunity
            | C::Block
            | C::Unfriend
            | C::Timeout
            | C::Kick
            | C::Ban
            | C::TransferOwnership
    )
}
