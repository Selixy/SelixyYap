// The words and the icon of each menu entry; Discord's client shows icons only in the header menu.
use selixyyap_core::{application::MenuChoice as C, i18n::tr};
use selixyyap_gpui_kit::Icon;

use super::Scope;

pub(crate) fn label(choice: C, scope: Scope) -> Option<&'static str> {
    let server = matches!(scope, Scope::Server | Scope::Header);
    Some(match choice {
        C::MarkRead => tr("place_menus.mark_as_read"),
        C::Call => tr("place_menus.start_call"),
        C::Mention => tr("place_menus.mention"),
        C::Message => tr("place_menus.send_a_message"),
        C::AddFriend => tr("place_menus.add_friend"),
        C::AcceptFriend => tr("place_menus.accept_friend_request"),
        C::CancelFriendRequest => tr("place_menus.cancel_friend_request"),
        C::Profile => tr("place_menus.profile"),
        C::CloseDm => tr("place_menus.close_dm"),
        C::Unfriend => tr("common.remove_friend"),
        C::Ignore => tr("common.ignore"),
        C::Unignore => tr("place_menus.stop_ignoring"),
        C::Unblock => tr("common.unblock"),
        C::Block => tr("common.block"),
        C::AddNote => tr("place_menus.add_note"),
        C::AddNickname => tr("place_menus.add_friend_nickname"),
        C::EditNickname => tr("place_menus.change_friend_nickname"),
        C::ServerNickname => tr("place_menus.change_nickname"),
        C::Roles => tr("common.roles_2"),
        C::Timeout => tr("common.time_out"),
        C::RemoveTimeout => tr("place_menus.remove_timeout"),
        C::Kick => tr("common.kick"),
        C::Ban => tr("common.ban"),
        C::TransferOwnership => tr("common.transfer_ownership"),
        C::CreateEvent => tr("place_menus.create_event"),
        C::ServerPrivacy => tr("place_menus.privacy_settings"),
        C::InviteToServer => tr("place_menus.invite_to_server"),
        C::JoinThread => tr("place_menus.join_thread"),
        C::LeaveThread => tr("place_menus.leave_thread"),
        C::CopyLink => tr("place_menus.copy_link"),
        C::Invite if server => tr("place_menus.invite_to_server"),
        C::Invite => tr("place_menus.invite_to_channel"),
        C::ServerSettings => tr("common.server_settings"),
        C::CreateChannel if matches!(scope, Scope::Channel) => {
            tr("place_menus.create_text_channel")
        }
        C::CreateChannel => tr("common.create_channel"),
        C::CreateCategory => tr("place_menus.create_category"),
        C::EditServerProfile => tr("place_menus.edit_server_profile"),
        C::LeaveServer => tr("place_menus.leave_server"),
        C::EditChannel if matches!(scope, Scope::Category) => tr("place_menus.edit_category"),
        C::EditChannel => tr("place_menus.edit_channel"),
        C::DuplicateChannel => tr("common.duplicate_channel"),
        C::DeleteChannel if matches!(scope, Scope::Category) => tr("place_menus.delete_category"),
        C::DeleteChannel => tr("place_menus.delete_channel"),
        C::PinChannel => tr("place_menus.pin_channel_to_top"),
        C::UnpinChannel => tr("place_menus.unpin_channel"),
        C::AddToChannelList => tr("place_menus.add_to_channel_list"),
        C::RemoveFromChannelList => tr("place_menus.remove_from_channel_list"),
        C::ServerNotifications | C::ChannelNotifications => tr("common.notification_settings"),
        C::HideMuted => tr("place_menus.hide_muted_channels"),
        C::ShowAllChannels => tr("place_menus.show_all_channels"),
        C::MuteServer => tr("place_menus.mute_server"),
        C::UnmuteServer => tr("place_menus.unmute_server"),
        C::CopyId => match scope {
            Scope::Server | Scope::Header => tr("place_menus.copy_server_id"),
            Scope::Category | Scope::Channel => tr("place_menus.copy_channel_id"),
            Scope::Direct | Scope::Person => tr("place_menus.copy_user_id"),
        },
        _ => return None,
    })
}

pub(crate) fn icon(choice: C, scope: Scope) -> Option<Icon> {
    if choice == C::CopyId {
        return Some(Icon::IdFilled);
    }
    if scope != Scope::Header {
        return None;
    }
    Some(match choice {
        C::Invite => Icon::UserPlus,
        C::ServerSettings => Icon::Settings,
        C::CreateChannel => Icon::CirclePlus,
        C::CreateCategory => Icon::FolderPlus,
        C::EditServerProfile => Icon::Pencil,
        C::LeaveServer => Icon::LogOut,
        C::MuteServer | C::ServerNotifications => Icon::BellOff,
        C::HideMuted => Icon::EyeOff,
        _ => return None,
    })
}
