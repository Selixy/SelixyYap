# `rooms.rs`

Moving between servers, DMs and rooms, and starting DMs.

## `picture_effects`

The commands that fetch `urls`. A picture a messenger's sidecar saved is
a `file:` address and is read from disk by the sidecar's actor; any other
address is downloaded.

## `MenuChoice`

What a conversation's or server's menu offers.

## `MenuChoice::OpenChat`

A voice channel's chat, without joining it.

## `MenuChoice::Profile`

The other person's profile, in a one-to-one DM.

## `MenuChoice::Message`

Open the DM with someone, starting it if need be.

## `MenuChoice::AddFriend`

Send someone a Discord friend request, accept theirs, or cancel
this account's.

## `MenuChoice::TrustMedia`

Download a messenger conversation's files by themselves, or stop.

## `MenuChoice::Pin`

Keep a DM at the top of the DM list on this device, or stop.

## `MenuChoice::Archive`

Put a server, a channel or a DM in the Archives, or bring it back.

## `MenuChoice::Call`

Start a DM's call, or join the one going on.

## `MenuChoice::AddNote`

Write this account's note on a Discord DM's other person, or the
nickname it gives them as a friend.

## `MenuChoice::CloseDm`

Close a one-to-one Discord DM.

## `MenuChoice::LeaveGroup`

Leave a group DM or a large group of a messenger, asking first.

## `MenuChoice::LeaveCommunity`

Leave a community of a messenger, with its groups, asking first.

## `MenuChoice::InviteToServer`

Send someone an invite to one of this account's Discord servers, in
a submenu of them; see `places.rs`.

## `MenuChoice::Mute`

Mute a Discord DM for one of [`MUTE_TIMES`], or unmute it.

## `MenuChoice::Apps`

Run an app's user command on them, from a submenu of those the open
room's command index offers; see `commands.rs`.

## `MenuChoice::CopyLink`

Copy a link to it that its network's apps open.

## `MenuChoice::CopyId`

Copy its id as its network knows it.

## `MenuChoice::Mention`

Mention them in the open channel's composer.

## `MenuChoice::ServerNickname`

Change their nickname in the server, or this account's own.

## `MenuChoice::Roles`

Give them roles or take them away, in a submenu of the server's.

## `MenuChoice::TransferOwnership`

Give the server to them, from Members in its settings.

## `MenuChoice::LocalMute`

Mute someone for this account alone, as a box to tick.

## `MenuChoice::SoundboardMute`

Mute the soundboard sounds someone plays, for this account alone,
as a box to tick.

## `MenuChoice::SelfMute`

This account's own mute and deafen in the call it's in here.

## `MenuChoice::MoveTo`

Move them to another voice channel, in a submenu of those.

## `MenuChoice::ServerMute`

Mute or deafen them for everyone, as boxes to tick, or take them
out of voice.

## `MenuChoice::MuteServer`

Mute a Discord server for one of [`MUTE_TIMES`], or unmute it.

## `MenuChoice::ServerNotifications`

A Discord server's notification level and its switches, in a submenu.

## `MenuChoice::HideMuted`

A box to tick that keeps a Discord server's muted channels out of
its channel list.

## `MenuChoice::Invite`

Make an invite link to a Discord server or channel.

## `MenuChoice::PinChannel`

Pin a Discord server's channel to the top of its channel list, for
this account wherever it signs in, or unpin it.

## `MenuChoice::AddToChannelList`

Add a Discord server's channel or category to its channel list, or
remove it, while the list shows only those this account follows;
or stop following the category a channel is followed through.

## `MenuChoice::ShowAllChannels`

Show every channel of a Discord server, or only those this account
follows; a checkbox.

## `MenuChoice::CreateChannel`

Make a channel in a Discord server, or one like a channel in its
category; make a category.

## `MenuChoice::EditChannel`

Change a Discord channel or category, copy a channel, or delete one.

## `MenuChoice::LeaveServer`

Leave a Discord server this account doesn't own.

## `MenuChoice::JoinThread`

Join a Discord thread this account isn't in, or leave one it is.

## `MenuChoice::EditServerProfile`

Change this account's nickname in a Discord server, through a
member's nickname dialog.

## `MenuChoice::ServerSettings`

Open a Discord server's settings, to the pages this account may
change.

## `MenuChoice::CollapseCategory`

Fold or unfold a category of the channel list, on this device only. The
window offers it, and [`MenuChoice::CollapseAllCategories`] and
[`MenuChoice::CloseAllFolders`], from what it shows: the core never
lists them.

## `MenuChoice::CollapseAllCategories`

Fold every category of the open server's channel list.

## `MenuChoice::CloseAllFolders`

Close every open folder of the server rail.

## `MUTE_TIMES`

How long [`MenuChoice::Mute`] mutes for, as Discord's client offers.

## `AppState::menu_choices`

What the menu of a listed server or conversation offers, in order;
nothing for one that isn't listed.

## `AppState::is_category`

Whether an id names a category of a listed Discord server: a room id
in the server that names none of its rooms. Only a category's heading
asks for a menu by one.
