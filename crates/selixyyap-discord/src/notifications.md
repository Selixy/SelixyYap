# `notifications.rs`

This account's notification settings for one server, or for its DMs, as
Discord keeps them in its user guild settings: the server's mute and
level, which mentions call on it, whether muted channels hide, and each
channel's and category's own mute and level, whether a channel is
pinned to the top of the channel list, and which channels and categories
the channel list follows when it lists only those. READY lists them in
`user_guild_settings`, USER_GUILD_SETTINGS_UPDATE replaces one, and
`PATCH /users/@me/guilds/{guild}/settings` changes them; see
<https://docs.discord.food/resources/user-settings>.

## `Level`

Which messages notify: Discord's `message_notifications`.

## `Level::Mentions`

Large servers default to it, so a server not yet known is treated so.

## `Level::from`

A level, or none where Discord's 3 means the server's default, or for
a channel its category's.

## `Level::code`

Discord's number for a level, 3 for none.

## `Mute`

A mute: whether it was set, and when it ends.

## `Mute::until`

When it ends, in Unix milliseconds; none while it lasts until unmuted.

## `Mute::read`

The `muted` flag and `mute_config` of a settings object, an
override or a thread member.

## `Mute::active`

Whether it's in force at `now`, in Unix milliseconds.

## `PINNED`

A channel override's flag that pins the channel to the top of the
channel list, Discord's `FAVORITED`.

## `OPT_IN_ENABLED`

A channel override's flag that follows the channel, or every channel in
a category, in a server whose channel list lists only those followed:
Discord's `OPT_IN_ENABLED`, which its client also sets with the first
pin.

## `OPT_IN_CHANNELS_ON`

A server's own flag that lists only the channels followed, which Discord's
client calls turning off Show All Channels: `OPT_IN_CHANNELS_ON`.

## `Override`

A channel's or category's own settings.

## `Override::level`

None: its category's level, or the server's.

## `Override::flags`

Its `flags`, such as [`PINNED`].

## `Override::pin_flags`

The flags that pin the channel, or unpin it, as Discord's client
writes them: pinning also opts the channel in, and unpinning leaves
that and every other flag as it was.

## `Override::followed`

Whether the channel list follows it, see [`OPT_IN_ENABLED`].

## `Override::follow_flags`

The flags that add the channel or category to the channel list, or
remove it, as Discord's client writes them: removing a channel
unpins it too.

## `Notifications`

This account's notification settings for one server, or its DMs.

## `Notifications::level`

None: the server's default, [`crate::ready::Server::default_level`].

The level that applies to a channel in `category`: its own, else
its category's, else this account's for the server, else
`default`, the server's.

## `Notifications::suppress_everyone`

@everyone and @here don't call on this account.

## `Notifications::suppress_roles`

Role mentions don't call on this account.

## `Notifications::hide_muted_channels`

Muted channels don't show in the channel list.

## `Notifications::overrides`

Channels' and categories' own settings, by id.

## `Notifications::flags`

The server's own `flags`, such as [`OPT_IN_CHANNELS_ON`].

## `Notifications::read`

A user guild settings object.

## `Notifications::of`

The settings a channel or category has of its own.

## `Notifications::channel_muted`

Whether a channel or category is muted itself at `now`.

## `Notifications::follows_only`

Whether the channel list lists only the channels followed, Show
All Channels turned off. Discord's client heeds it only in a
Community server.

## `Notifications::follows`

Whether the channel list follows a channel, itself or through its
`category`.

## `Notifications::follows_any`

Whether the channel list follows any channel or category.

## `Notifications::show_all_flags`

The server's flags with Show All Channels turned on, or off with
`show` false, the rest as they were.

## `Notifications::pinned`

The channels pinned to the top of the channel list, in no order.

## `Notifications::next_end`

The soonest end, after `now`, of a mute in force, server's or
channel's, when the muted state shown changes by itself.

## `Change`

A change to a server's or a channel's notification settings.

## `Change::Mute`

Mute for `seconds`, or with none until unmuted; or unmute with
`muted` false.

## `Change::Level`

Which messages notify; none for the category's or server's default.

## `Change::HideMutedChannels`

These are the server's alone.

## `Change::body`

The body of `PATCH /users/@me/guilds/{guild}/settings` that makes this
change, to the server or with `channel`, to a channel or category in
it: Discord takes the channels' overrides by id, and keeps what a
body leaves out. None for a change only a server has.

## `show_all_body`

The body of `PATCH /users/@me/guilds/{guild}/settings` that sets the
server's own `flags`, which turn Show All Channels on or off, and the
`flags` of the channels it `follow`s with them, as Discord's client
follows every channel when it turns Show All Channels off with none
followed; see [`Notifications::show_all_flags`].
