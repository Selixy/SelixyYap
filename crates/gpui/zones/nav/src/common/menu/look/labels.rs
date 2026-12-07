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
        C::LeaveGroup => tr("place_menus.leave_group"),
        C::Mute => tr("place_menus.mute_conversation"),
        C::Unmute => tr("place_menus.unmute_conversation"),
        C::Pin => tr("common.pin"),
        C::Unpin => tr("common.unpin"),
        C::Unfriend => tr("common.remove_friend"),
        C::Ignore => tr("common.ignore"),
        C::Unignore => tr("place_menus.stop_ignoring"),
        C::Unblock => tr("common.unblock"),
        C::Block => tr("common.block"),
        C::AddNote => tr("place_menus.add_note"),
        C::AddNickname => tr("place_menus.add_friend_nickname"),
        C::EditNickname => tr("place_menus.change_friend_nickname"),
        C::ServerNickname => tr("Change Nickname"),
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
        C::OpenChat => tr("place_menus.open_chat"),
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
        C::CopyChannelId => tr("place_menus.copy_channel_id"),
        C::CollapseCategory => tr("place_menus.collapse_category"),
        C::CollapseAllCategories => tr("place_menus.collapse_all_categories"),
        C::CloseAllFolders => tr("place_menus.close_all_folders"),
        C::MoveRailTile => tr("place_menus.move_server_to"),
        C::CopyId => match scope {
            Scope::Server | Scope::Header => tr("place_menus.copy_server_info"),
            Scope::Category => tr("place_menus.copy_category_id"),
            Scope::Channel | Scope::Folder | Scope::Group => tr("place_menus.copy_channel_id"),
            Scope::Direct | Scope::Person => tr("place_menus.copy_user_id"),
        },
        _ => return None,
    })
}

pub(crate) fn icon(choice: C, scope: Scope) -> Option<Icon> {
    if matches!(choice, C::CopyId | C::CopyChannelId)
        && !matches!(scope, Scope::Server | Scope::Header)
    {
        return Some(Icon::IdFilled);
    }
    match (scope, choice) {
        (Scope::Direct | Scope::Group, C::Pin) => return Some(Icon::Pin),
        (Scope::Direct | Scope::Group, C::Unpin) => return Some(Icon::PinOff),
        (Scope::Header, _) => {}
        _ => return None,
    }
    Some(match choice {
        C::Invite => Icon::UserPlus,
        C::ServerSettings => Icon::Settings,
        C::CreateChannel => Icon::CirclePlus,
        C::CreateCategory => Icon::FolderPlus,
        C::EditServerProfile => Icon::Pencil,
        C::LeaveServer => Icon::LogOut,
        C::CreateEvent => Icon::CalendarPlus,
        C::ServerNotifications => Icon::Bell,
        C::ServerPrivacy => Icon::Shield,
        C::MuteServer => Icon::BellOff,
        C::HideMuted => Icon::EyeOff,
        C::CopyId => Icon::CircleInfoFilled,
        _ => return None,
    })
}

pub(crate) fn names_level(scope: Scope) -> bool {
    scope != Scope::Header
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_menu_copies_the_server_info_behind_an_information_icon() {
        assert_eq!(icon(C::CopyId, Scope::Header), Some(Icon::CircleInfoFilled));
        assert_eq!(icon(C::CopyId, Scope::Server), None);
    }

    #[test]
    fn only_the_header_menu_leaves_the_notification_level_unnamed() {
        assert!(!names_level(Scope::Header));
        assert!(names_level(Scope::Server));
        assert!(names_level(Scope::Channel));
    }
}
