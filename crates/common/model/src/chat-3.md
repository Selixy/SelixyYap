# `chat.rs` (3)

## `Blocked::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `Friend`

A Discord friend, as the friends list shows them.

## `Friend::id`

Their Discord user id.

## `Friend::name`

The nickname this account gave them, else their name.

## `Friend::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `Friend::decoration`

The address of the decoration they wear around it.

## `Friend::presence`

Whether they're around, when Discord says, and their custom status or
what they're doing.

## `Friend::since`

When they became friends, in Unix milliseconds; written out only for
the profile on screen.

## `Staged`

A file waiting in the composer to go with the next message.

## `Staged::image`

A picture the composer can preview.

## `Staged::spoiler`

Covered until clicked, where the room's network has spoilers.

## `Staged::read`

The file at `path`, if it's one a message here may carry: at most
`limit` bytes.

## `Refusal`

Why files dropped on the window can't go with the next message, in the
words of Discord's client, which refuses such a drop whole.

## `Refusal::Invalid`

Something other than files, such as a folder.

## `Refusal::TooMany`

With the files already waiting, more than [`MAX_FILES`].

## `Refusal::TooLarge`

One is larger than the conversation's limit, in bytes.

## `Refusal::of`

Why files dropped with `staged` waiting and a limit of `limit` bytes
each can't go, if they can't.

## `OutgoingFile`

A file going with a message.

## `OutgoingFile::spoiler`

Marked as a spoiler, which only Discord keeps.

## `file_size`

A file size as people read it: bytes, KB, then MB.

## `sync_list`

Makes `list` share `items`, keeping what it held at each place where the
item there is the same one, or equal to it. Returns whether it changed.

## `share_list`

[`sync_list`] for items made afresh: the list keeps what it held where
that's equal to the new item, so whoever shares it goes on sharing it.

## `VoicePerson::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `VoicePerson::muted`

Muted or deafened, by themselves or by a Discord server.

## `VoicePerson::server_muted`

Muted or deafened by the Discord server, which shows in red.

## `VoicePerson::streaming`

Sharing their screen.

## `VoicePerson::video`

Their camera is on.

## `VoicePerson::elsewhere`

This account, in the call on another client, as Discord shows it:
dimmed, without its icons.

## `ChatServer::discord`

A Discord server, reached through the linked Discord account.

## `ChatServer::muted`

Its unread messages don't mark it in the rail; mentions still do.

## `ChatServer::silent`

Nothing from it counts on the rail, mentions included: a large
messenger group set to notify nothing (see `group_servers`).

## `ChatServer::unavailable`

Out of reach in a Discord outage, shown as last known until it's back.

## `ChatServer::icon`

The address of the server's icon; see [`DiscordCommand::Pictures`].

## `ChatServer::tag`

The tag its members can wear, if it offers one.

## `ChatServer::folder`

The folder it sits in on the rail. A folder's servers come one after
another in [`RoomIndex::servers`].

## `ChatServer::hide_muted`

Its muted channels stay out of the channel list, as this account's
Discord notification settings for it say.

## `ChatServer::community`

A Discord Community server, whose channel list opens Browse
Channels.

## `ChatServer::afk_channel`

The room id of its inactive (AFK) voice channel, which the rail
leaves out of who is in voice, as Discord's server list does.

## `ChatServer::pinned`

The room ids of the channels this account pinned to the top of its
channel list, a Discord server's, in the order they show there.

## `ChatServer::banner`

The address of its banner, which tops its channel list.

## `ChatServer::verified`

Verified or partnered, which its name carries a tick for.

## `ChatServer::events`

Its scheduled events that haven't ended, soonest first, which its
channel list counts in an "N Events" row.

## `ChatServer::boosts`

How many boosts it has, when its owner shows the boost progress bar
above its channels.

## `ChatServer::premium_tier`

Its boost level, 1 to 3, which its header shows as a badge; none
below level 1.
