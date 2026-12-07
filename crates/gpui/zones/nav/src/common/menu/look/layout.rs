// Which entries a menu offers and how Discord's client groups them between separators.
use selixyyap_core::application::{AppState, MenuChoice as C};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Server,
    Header,
    Category,
    Folder,
    Channel,
    Direct,
    Group,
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
    &[C::ServerSettings, C::ServerPrivacy, C::EditServerProfile],
    &[C::CreateChannel, C::CreateCategory, C::CreateEvent],
    &[C::MoveRailTile],
    &[C::LeaveServer],
    &[C::CopyId],
];

const HEADER: Groups = &[
    &[
        C::Invite,
        C::ServerSettings,
        C::CreateChannel,
        C::CreateCategory,
        C::CreateEvent,
    ],
    &[C::ServerNotifications, C::ServerPrivacy],
    &[C::EditServerProfile, C::ShowAllChannels, C::HideMuted],
    &[C::LeaveServer],
    &[C::CopyId],
];

pub(crate) const BELL: Groups = &[&[C::ChannelMute]];

const CATEGORY: Groups = &[
    &[C::MarkRead],
    &[C::CollapseCategory, C::CollapseAllCategories],
    &[C::ChannelMute, C::ChannelNotifications],
    &[C::EditChannel, C::CreateChannel, C::DeleteChannel],
    &[C::CopyId],
];

const FOLDER: Groups = &[&[C::MarkRead], &[C::MoveRailTile], &[C::CloseAllFolders]];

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
    &[C::OpenChat],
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
    &[C::Pin, C::Unpin],
    &[
        C::Profile,
        C::Call,
        C::AddNote,
        C::AddNickname,
        C::EditNickname,
        C::CloseDm,
    ],
    &[
        C::InviteToServer,
        C::AddFriend,
        C::AcceptFriend,
        C::CancelFriendRequest,
        C::Unfriend,
        C::Ignore,
        C::Unignore,
        C::Block,
        C::Unblock,
    ],
    &[C::Mute, C::Unmute],
    &[C::CopyId, C::CopyChannelId],
];

const GROUP: Groups = &[
    &[C::MarkRead],
    &[C::Pin, C::Unpin],
    &[C::Mute, C::Unmute],
    &[C::LeaveGroup],
    &[C::CopyId],
];

const PERSON: Groups = &[
    &[
        C::Profile,
        C::Mention,
        C::Message,
        C::Call,
        C::AddNote,
        C::AddNickname,
        C::EditNickname,
    ],
    &[
        C::ServerNickname,
        C::InviteToServer,
        C::AddFriend,
        C::AcceptFriend,
        C::CancelFriendRequest,
        C::Unfriend,
        C::Ignore,
        C::Unignore,
        C::Block,
        C::Unblock,
    ],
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
    } else if state.is_folder(place) {
        Scope::Folder
    } else {
        let direct = state
            .rooms
            .iter()
            .find(|room| room.id == place && room.direct);
        match direct {
            Some(room) if room.person.is_none() => Scope::Group,
            Some(_) => Scope::Direct,
            None => Scope::Channel,
        }
    }
}

pub(crate) fn groups(scope: Scope) -> Groups {
    match scope {
        Scope::Server => SERVER,
        Scope::Header => HEADER,
        Scope::Category => CATEGORY,
        Scope::Folder => FOLDER,
        Scope::Channel => CHANNEL,
        Scope::Direct => DIRECT,
        Scope::Group => GROUP,
        Scope::Person => PERSON,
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
            | C::Timeout
            | C::Kick
            | C::Ban
            | C::TransferOwnership
    )
}
