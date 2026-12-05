# `places.rs`

The menus of Discord servers, their categories and their channels: what
they offer beyond a conversation's menu, by what this account may do
there and how the server notifies it. A server's header opens the same
choices as its menu in the rail, in the order Discord's dropdown has.

## `ListedCategory`

A Discord category as the channel list heads its channels with it.

## `ListedCategory::id`

Its room id, which its menu takes.

## `ListedCategory::empty`

No channel sits in it, so it shows as its heading alone.

## `HEADER`

The server menu's choices its header's dropdown lists, in its order.

## `LeaveDialog`

Asks before leaving a Discord server or group DM.

## `LeaveDialog::place`

The server's or group's id and name.

## `LeaveDialog::group`

A group DM, which its dialog offers to leave `silent`ly, without
telling its other members.

## `LeaveDialog::bridged`

A group or a community of another messenger, left through its
sidecar with nobody told apart: no `silent` choice.

## `SLOWMODES`

The slowmodes Discord's channel settings offer, in seconds: off, then
5 seconds to 6 hours.

## `CHANNEL_NAME_LIMIT`

The longest name and topic Discord's channel settings take.

## `ChannelDialog`

A dialog that makes, changes or deletes a Discord channel or category.

## `ChannelDialog::server`

The server's id and name.

## `ChannelDialog::name`

The name of what it's about: the channel or category, or for one to
make, the category it goes in; empty for none.

## `ChannelDialog::kind`

What it makes, changes or deletes.

## `ChannelDialog::settings`

Its settings as they stand; none while Discord sends them.

## `ChannelAsk`

What a [`ChannelDialog`] does, with the room id of the channel or
category it's about.

## `ChannelAsk::Create`

Make one, inside this category, if any.

## `ChannelAsk::Duplicate`

Make a copy of this channel.

## `INVITE_AGES`

How long an invite lasts, in seconds, as Discord's invite dialog offers:
30 minutes, an hour, 6 and 12 hours, a day, 7 days, and for good.

## `INVITE_USES`

How many times an invite works, any number first.

## `FIRST_INVITE`

What a new invite dialog's link starts with, as in Discord: 7 days, any
number of times.

## `InviteDialog`

An invite dialog: where it invites to, and the link Discord made.

## `InviteDialog::server`

The server's name.

## `InviteDialog::room`

The channel the link lands people in, by its room id, and its name.

## `InviteDialog::max_age`

How long the link lasts, in seconds, 0 for good, and how many times
it works, 0 for any number.

## `InviteDialog::link`

The link, once Discord made it.

## `Application::menu_choices`

What the menu of a listed server, Discord category or conversation
offers, in order; nothing for one SelixyYap doesn't know. A Discord
server's and its categories' menus offer what this account may do
there, as Discord's do.

## `Application::header_choices`

What a Discord server's header opens: the choices of its menu that
Discord's dropdown lists, in that order, so the two agree.

## `Application::discord_server`

A listed Discord server.

## `Application::discord_channel`

A listed channel of a Discord server.

## `Application::discord_server_choices`

The server menu: marking it read, inviting, its notifications, then
copying.

## `Application::may_leave`

Whether this account may leave a Discord server: any but one it
owns, which Discord asks to hand on or delete instead.

## `Application::ask_leave`

Asks before leaving a Discord server, from its menu.

## `Application::leave`

Leaves the server or group DM the dialog asked about. A server's
GUILD_DELETE takes it out of the list, and SelixyYap to the DMs if it
was open; a group's CHANNEL_DELETE takes it out of the DM list.

## `Application::may_create_channel`

Whether this account may create a channel in a category, for the "+" on
its heading.

## `Application::manages`

Whether this account may make, change and delete channels in a
Discord server, category or channel, while Discord takes it.

## `Application::edits`

Whether a channel's or category's settings have a page this account
may change: Overview with Manage Channels, Permissions with Manage
Permissions there.

## `Application::discord_channel_choices`

A Discord channel's menu: a conversation's, with inviting to it and
pinning it before its link, and its notifications after, as in
Discord's menu.

## `Application::thread_state`

Whether this account is in a Discord thread, by its room id; none for
a room that isn't a thread SelixyYap knows.
Whether this account is in a Discord thread, and whether it's
archived; none for a room that isn't a thread.

## `Application::thread_followed`

Whether this account follows a Discord thread, by its room id, where
it may join or leave it now: nothing while Discord is away.

## `Application::thread_more_choices`

What a Discord thread header's More menu offers, by its room id, as
Discord's does: the thread's menu, less marking it read.
