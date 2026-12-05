# `chat.rs` (7)

## `ProfileBadgeLevel::progress`

How far along they are.

## `ProfileBadgeLevel::picture`

The address of the large picture of the level.

## `ProfileServer`

A server a profile's person shares with this account.

## `ProfileServer::id`

As in [`ChatServer::id`].

## `ProfileServer::icon`

The addresses of its icon and banner; see [`DiscordCommand::Pictures`].

## `ProfileServer::members`

How many members it has, when known, and channels this account sees.

## `ProfileServer::nick`

The person's nickname there, when they set one.

## `ProfileFriend`

A friend a profile's person shares with this account.

## `ProfileFriend::id`

Their Discord user id.

## `ProfileFriend::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `ProfileRole::color`

Its RGB colour, for a coloured Discord role.

## `ChatMember::bot`

A Discord application's account, which the list marks APP.

## `ChatMember::name`

The display name, or the user ID without one, as on the member's messages.

## `ChatMember::username`

Their Discord username, such as `ann`.

## `ChatMember::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `ChatMember::decoration`

The address of the decoration they wear around it, and their
nameplate, which a member list draws behind their row.

## `ChatMember::style`

How they draw their name.

## `ChatMember::group`

The heading Discord lists them under, with its size, such as
`Online — 12`.

## `ChatMember::group_icon`

The address of the picture of the role their group is, and of the
highest of their roles that has one, which a member list draws by
the group's heading and by their name.

## `ChatMember::presence`

Whether they're around.

## `ChatMember::color`

The RGB colour of their name, from their highest coloured Discord role.

## `ChatMember::activity`

Their custom status, else what they're doing, from Discord, and
what they're doing in full.

## `ChatMember::roles`

Their Discord roles' ids, as far as they're known, shared with what
learned them. See `application::Application::server_roles`.

## `ChatMember::timed_out_until`

When their Discord timeout ends, in Unix milliseconds, while they're
timed out as far as SelixyYap knows.

## `ChatMember::tag`

The server tag they wear by their name, on Discord.

## `ChatMember::boosting_since`

Since when they've boosted the Discord server, in Unix milliseconds,
while they do.

## `Contact`

Someone to start a DM with.

## `Contact::id`

Their Discord user id.

## `Contact::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `Contact::detail`

Who they are to this account, such as "Discord friend".

## `MentionGroup`

A role or group a message can mention, such as a Discord role or @everyone.

## `MentionGroup::mention`

How a message says it on its network, such as `<@&20>` or `@everyone`.

## `MentionGroup::color`

The RGB colour of the role.

## `MentionGroup::channel`

A channel, which `#` mentions, rather than a role or group.

## `MentionGroup::voice`

A voice channel, which the suggestions mark with a speaker.

## `Presence`

Whether a Discord member is around, as their status dot shows.

## `Presence::Mobile`

Online, and only on a phone.

## `Delivery`

Where a message is in the SDK's persistent send queue.

## `Delivery::Waiting`

A connection problem paused the queue; SelixyYap sends it when the connection returns.

## `Delivery::Failed`

The server refused it; it stays until the user retries or cancels it.

## `Receipt`

How far an own message of another messenger has got, as that messenger's
own ticks show it: none for what has no such marks (Discord, the messages
of others).

## `Receipt::Sending`

On its way to the messenger's server.

## `Receipt::Sent`

The server has it.

## `Receipt::Delivered`

It reached the other person's device, or all the group's.

## `Receipt::Read`

The other person read it, or all the group.

## `Reply::avatar`

The address of the author's avatar, where the network gives one; see
[`DiscordCommand::Pictures`].
