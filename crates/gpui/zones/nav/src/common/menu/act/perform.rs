use gpui::{App, ClipboardItem, Entity};
use selixyyap_core::{
    application::{
        Action, ChannelAsk, MenuChoice, OwnershipInput, PersonAsk, network_id, network_link,
    },
    chat::{ChannelKind, MemberChange, Muting, RelationshipChange},
    i18n::tr,
};
use selixyyap_gpui_session::Session;

pub(crate) fn dispatch(session: &Entity<Session>, action: Action, cx: &mut App) {
    session.update(cx, |session, cx| session.dispatch(action, cx));
}

fn action(
    place: String,
    user: Option<String>,
    server: Option<String>,
    choice: MenuChoice,
) -> Option<Action> {
    let location = tr("place_menus.context_menu");
    Some(match choice {
        MenuChoice::MarkRead => Action::MarkRead(place),
        MenuChoice::CreateEvent => Action::OpenNewEvent(place),
        MenuChoice::ServerPrivacy => Action::OpenServerPrivacy(place),
        MenuChoice::JoinVoice | MenuChoice::Call => Action::RequestJoinVoice(place),
        MenuChoice::OpenChat => Action::OpenChat(place),
        MenuChoice::Mute | MenuChoice::Unmute => Action::MuteDm {
            room: place,
            muting: if choice == MenuChoice::Mute {
                Muting::Always
            } else {
                Muting::Off
            },
        },
        MenuChoice::JoinThread | MenuChoice::LeaveThread => Action::JoinThread {
            room: place,
            join: choice == MenuChoice::JoinThread,
            location: tr("place_menus.context_menu"),
        },
        MenuChoice::CloseDm => Action::CloseDm(place),
        MenuChoice::LeaveGroup => Action::AskLeaveGroup(place),
        MenuChoice::Pin | MenuChoice::Unpin => Action::Pin {
            room: place,
            pinned: choice == MenuChoice::Pin,
        },
        MenuChoice::Invite => Action::OpenInvite(place),
        MenuChoice::ServerSettings => Action::OpenServerSettings(place),
        MenuChoice::EditServerProfile => Action::EditServerProfile(place),
        MenuChoice::LeaveServer => Action::AskLeaveServer(place),
        MenuChoice::EditChannel => Action::OpenChannelSettings(place),
        MenuChoice::CreateChannel => Action::NewChannel {
            place,
            kind: ChannelKind::Text,
        },
        MenuChoice::CreateCategory => Action::NewChannel {
            place,
            kind: ChannelKind::Category,
        },
        MenuChoice::DuplicateChannel => Action::AskChannel(ChannelAsk::Duplicate(place)),
        MenuChoice::DeleteChannel => Action::AskChannel(ChannelAsk::Delete(place)),
        MenuChoice::PinChannel | MenuChoice::UnpinChannel => Action::PinChannel {
            room: place,
            pinned: choice == MenuChoice::PinChannel,
        },
        MenuChoice::AddToChannelList | MenuChoice::RemoveFromChannelList => Action::FollowChannel {
            room: place,
            follow: choice == MenuChoice::AddToChannelList,
        },
        MenuChoice::Mention => Action::MentionPerson(user?),
        MenuChoice::Message => Action::MessagePerson(user?),
        MenuChoice::AddFriend | MenuChoice::AcceptFriend => Action::Befriend(user?),
        MenuChoice::CancelFriendRequest => Action::RemoveFriendRequest(user?),
        MenuChoice::Profile => Action::ShowProfile {
            user: user?,
            large: true,
        },
        MenuChoice::Unfriend => Action::AskPerson {
            user: user?,
            ask: PersonAsk::Unfriend,
            location,
        },
        MenuChoice::Ignore | MenuChoice::Unignore => Action::ChangeRelationship {
            user: user?,
            change: match choice {
                MenuChoice::Ignore => RelationshipChange::Ignore,
                _ => RelationshipChange::Unignore,
            },
            location,
        },
        MenuChoice::Block => Action::AskPerson {
            user: user?,
            ask: PersonAsk::Block,
            location,
        },
        MenuChoice::Unblock => Action::AskPerson {
            user: user?,
            ask: PersonAsk::Unblock,
            location,
        },
        MenuChoice::AddNote => Action::AskPerson {
            user: user?,
            ask: PersonAsk::Note,
            location,
        },
        MenuChoice::AddNickname | MenuChoice::EditNickname => Action::AskPerson {
            user: user?,
            ask: PersonAsk::Nickname,
            location,
        },
        MenuChoice::ServerNickname | MenuChoice::Timeout | MenuChoice::Kick | MenuChoice::Ban => {
            let ask = match choice {
                MenuChoice::ServerNickname => PersonAsk::ServerNickname,
                MenuChoice::Timeout => PersonAsk::Timeout,
                MenuChoice::Kick => PersonAsk::Kick,
                _ => PersonAsk::Ban,
            };
            Action::AskMember {
                place: server?,
                user: user?,
                ask,
            }
        }
        MenuChoice::RemoveTimeout => Action::ChangeMember {
            place: server?,
            user: user?,
            change: MemberChange::Timeout {
                until_ms: None,
                reason: String::new(),
            },
        },
        MenuChoice::TransferOwnership => Action::Ownership(OwnershipInput::Transfer(user?)),
        _ => return None,
    })
}

fn person_of(session: &Entity<Session>, place: &str, cx: &App) -> Option<String> {
    let state = session.read(cx).state();
    let room = state.rooms.iter().find(|room| room.id == place);
    room.and_then(|room| room.person.clone())
        .or_else(|| room.is_none().then(|| place.to_owned()))
}

pub(crate) fn perform(session: &Entity<Session>, place: &str, choice: MenuChoice, cx: &mut App) {
    let copied = match choice {
        MenuChoice::CopyLink => Some(network_link(place)),
        MenuChoice::CopyId => {
            let own = person_of(session, place, cx).unwrap_or_else(|| place.to_owned());
            Some(network_id(&own).to_owned())
        }
        MenuChoice::CopyChannelId => Some(network_id(place).to_owned()),
        _ => None,
    };
    if let Some(text) = copied {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
    } else {
        let user = person_of(session, place, cx);
        let server = user
            .as_deref()
            .and_then(|user| session.read(cx).app().member_place(user).map(str::to_owned));
        if let Some(action) = action(place.to_owned(), user, server, choice) {
            dispatch(session, action, cx);
        }
    }
}
