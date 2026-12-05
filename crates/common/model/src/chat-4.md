# `chat.rs` (4)

## `ChatServer::is_group`

A large group of another messenger, shown as a server with one
channel: its id is its conversation's.

## `ChatServer::source`

The network whose logo marks it on the rail.

## `ServerEvent`

A Discord server's scheduled event, as its events list shows it.

## `ServerEvent::start`

When it starts, in seconds since the epoch.

## `ServerEvent::location`

Where it is, if it says.

## `ServerEvent::active`

Under way now.

## `ChannelPlacement`

Where a Discord channel or category goes in its server's channel list.

## `ChannelPlacement::position`

Its position among those it lists with.

## `ChannelPlacement::parent`

For a channel moving to another category, that category's room id,
none for none.

## `ServerRole`

A Discord server's role, as a roles menu lists it.

## `ServerRole::position`

Higher roles list first, and outrank lower ones.

## `ServerRole::color`

Its RGB colour, if it has one.

## `ServerRole::managed`

An integration such as a bot or boosting gives it; nobody grants or
takes it by hand.

## `Permission`

What a Discord server's roles may let this account do, as Discord names
it: `application::Application::may` asks.

## `Permission::Moderate`

Time members out.

## `Permission::ChangeNickname`

Change its own nickname.

## `Permission::ReadHistory`

Read a channel's earlier messages, which its list of threads needs
for the archived ones and its search, and starting a public thread.

## `Permission::ManageMessages`

Remove others' reactions, among more.

## `Permission::SendPolls`

Post polls, besides sending messages.

## `Permission::ManageThreads`

Manage threads and forum posts, and give posts a forum's moderated
tags.

## `Permission::Connect`

Join a voice channel.

## `Permission::Settings`

Any permission that opens the server's settings: Manage Server,
Manage Roles, Ban Members and more, as Discord's client has them.

## `Permission::MuteMembers`

Mute, deafen, and move or disconnect members in voice channels.

## `Permission::ManageExpressions`

Change and delete any of a server's emoji and stickers, and add
them and change one's own.

## `Permission::UseExternalEmojis`

Using another server's emoji here, in a message or a reaction.

## `Permission::UseExternalStickers`

Sending another server's stickers here.

## `Permission::CreateEvents`

Create scheduled events, as Discord's client asks before showing its
Events row: managing them all isn't enough on its own.

## `NotifyLevel`

Which messages notify, in a Discord server or channel.

## `Notifications`

How a Discord server, channel or category notifies this account.

## `Notifications::muted`

Muted itself, at least till `muted_until`. A channel in a muted
category shows muted too ([`ChatRoom::muted`]), but isn't itself.

## `Notifications::muted_until`

When the mute ends, in Unix milliseconds; none while it lasts until
unmuted.

## `Notifications::level`

Its own level; none to follow its category, or for a server, the
server's default.

## `Notifications::inherited`

The level that applies when `level` is none, as a menu's subtitle
shows it.

## `ServerNotifications`

How a Discord server notifies this account, and its switches.

## `ServerNotifications::suppress_everyone`

@everyone and @here don't call on this account.

## `ServerNotifications::suppress_roles`

Role mentions don't call on this account.

## `ServerNotifications::hide_muted`

See [`ChatServer::hide_muted`].

## `ServerNotifications::show_all`

Its channel list shows every channel, not only those this account
follows; none where it can't choose, outside a Community server.

## `ServerNotifications::local`

Kept on this device, not by Discord: a messenger group's, which has
the levels and none of the switches.

## `NotificationChange`

A change to a Discord server's, channel's or category's notification
settings.

## `NotificationChange::Level`

Which messages notify; none to follow the category's or the server's.

## `NotificationChange::HideMuted`

The rest are a server's alone.

## `ChannelKind`

What a Discord channel is: a text or voice channel, or a category.

## `ChannelSettings`

What a Discord channel's dialog sets: its name, and for a text channel
its topic, how many seconds its slowmode makes each person wait between
messages, and whether it's age-restricted.
