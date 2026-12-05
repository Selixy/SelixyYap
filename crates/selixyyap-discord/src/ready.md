# `ready.rs`

The parts of Discord's gateway payloads SelixyYap reads. User accounts get a
different shape from bots, and capability bits change it further, so read
fields defensively.

## `PICTURE_SIZE`

Discord serves pictures in powers of two; this covers the 80px avatar in a
call. Larger ones would cost memory for every person shown.

## `ANNOUNCEMENT_THREAD`

Thread channel types.

## `permission`

Discord's permission bits, as roles and channel overwrites carry them;
see <https://docs.discord.food/topics/permissions>.

## `permission::ADD_REACTIONS`

Adding a reaction nobody has added to a message yet; adding to one
already there needs only reading the channel's history.

## `permission::MANAGE_MESSAGES`

Deleting others' messages and removing their reactions.

## `permission::MUTE_MEMBERS`

Muting, deafening and moving members in voice channels; moving
takes them out of voice too.

## `permission::MANAGE_GUILD_EXPRESSIONS`

Changing and deleting any of a server's emoji, stickers and sounds.

## `permission::USE_EXTERNAL_EMOJIS`

Using another server's emoji, for those with Nitro.

## `permission::MANAGE_EVENTS`

Editing and cancelling any of a server's scheduled events.

## `permission::MANAGE_THREADS`

Seeing every private thread, and sending in locked ones.

## `permission::USE_EXTERNAL_STICKERS`

Sending another server's stickers, for those with Nitro.

## `permission::MODERATE_MEMBERS`

Timing members out.

## `permission::USE_SOUNDBOARD`

Playing the soundboard's sounds in voice channels, with `SPEAK`.

## `permission::CREATE_GUILD_EXPRESSIONS`

Adding emoji, stickers and sounds, and changing one's own.

## `permission::CREATE_EVENTS`

Creating scheduled events, and editing and cancelling one's own.

## `permission::USE_EXTERNAL_SOUNDS`

Playing other servers' sounds, for those with Nitro.

## `permission::SEND_POLLS`

Posting polls, besides sending messages.

## `permission::PIN_MESSAGES`

Pinning messages and unpinning them, which `MANAGE_MESSAGES` once gave.

## `permission::BYPASS_SLOWMODE`

Sending without waiting out a channel's slowmode, which
`MANAGE_MESSAGES` and `MANAGE_CHANNELS` give too.

## `permission::ALL`

Every permission, as the owner and administrators hold.

## `permission::SETTINGS`

Any of these opens a server's settings, as Discord's client has it
in `canAccessGuildSettings`.

## `Timeout`

A member's timeout: until it ends, Discord leaves them only viewing
channels and reading their history, unless they own the server or are
administrators.

## `Timeout::until`

When it ends, in Unix milliseconds.

## `Server::icon`

The address of the server's icon, if it has one.

## `Server::banner`

The address of its banner, if it has one.

## `Server::tag`

The tag its members can wear, if it offers one.

## `Server::member_count`

How many members it has, as of READY or GUILD_CREATE.

## `Server::text_channels`

Text and announcement channels, in Discord's order.

## `Server::threads`

The threads SelixyYap knows of in its text and announcement channels,
the newest first: those this account joined that are still active,
which Discord sends, and others it opened. Each has
[`Channel::thread`], and its channel for [`Channel::parent`].

## `Server::categories`

Categories by id, which group and order the channels in them.

## `Server::roles`

Each role's permission bits, by role id. The @everyone role has the
server's id.

## `Server::role_names`

Role names by id, for mentions.

## `Server::role_colors`

The position and RGB colour of each coloured role, by id.

## `Server::role_icons`

The address of the picture of each role that has one, which a member
list draws by the role's name.

## `Server::role_positions`

Each role's position, by id: higher roles list first.

## `Server::mentionable_roles`

Roles anyone may mention, by id.

## `Server::managed_roles`

Roles an integration such as a bot or boosting manages, by id: nobody
grants or takes them by hand.

## `Server::default_level`

Which messages notify its members unless they choose: Discord's
`default_message_notifications`.

## `Server::forwarding_disabled`

The server turned forwarding its messages off, a feature it lists
as `FORWARDING_DISABLED`.

## `Server::verified`

Verified or Partnered, which Discord's client won't give away.

## `Server::community`

A Community server, where the channel list may list only the
channels this account follows; see
[`crate::marked::MarkedServer::follows_only`].

## `Server::rules_channel`

The channel its rules are in, from `rules_channel_id`.

## `Server::afk_channel`

Its inactive voice channel, from `afk_channel_id`, which Discord's
server list leaves out of who is in voice.
