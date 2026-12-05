# `chat.rs` (2)

## `ChatRoom::voice_started`

When the session of a Discord voice channel with people in it
started, in Unix seconds, as Discord says; its row counts from it.

## `ChatRoom::last_activity`

When its newest message came, in Unix milliseconds, for the DM list to
order its conversations by across networks; none for a room the list
leaves where its network put it.

## `ChatRoom::group`

Where a messenger's group sits in a community and in the lists.

## `GroupPlace`

What a messenger says of a group's place, all of it from the messenger's
own settings: a WhatsApp Community is a conversation of its own that is
no room, and its groups are the channels of its server.

## `GroupPlace::community`

A community itself: it names and pictures its server and is no
channel.

## `GroupPlace::parent`

The room id of the community this group belongs to.

## `GroupPlace::archived`

Archived on the messenger: listed last, greyed.

## `GroupPlace::is_group`

A group of several people, not a one-to-one conversation.

## `GroupPlace::position`

The order the messenger gives a community's groups, from 1; 0 when
it gave none.

## `sort_dms`

Orders the DM list: pinned DMs first, in the order they were pinned; the
others by their newest message, whatever the network. A room with no
activity time stays ahead of them where it was, and rooms
with the same time keep their order, so Discord's DMs keep Discord's.

## `ChatRoom::is_large_group`

A bridged messenger's group with more people than
[`crate::network::LARGE_GROUP`], which the DM list leaves out.

## `ChatRoom::leaves_dms`

It is no DM: a community, a group of one, or a large group, each a
server or a channel of one.

## `ChatRoom::in_community`

A group of a community, a channel of its server rather than a DM or
a server of its own.

## `ChatRoom::has_text`

It has messages: every room, as a Discord
voice channel has a chat beside its call.

## `ChatRoom::voice_chat`

A voice channel with a chat beside its call that this account may
read.

## `ChatRoom::call_encrypted`

A call here is end-to-end encrypted: Discord's always are, by DAVE.

## `Reacts`

What reacting an account may do in a room, as Discord's client works it
out.

## `Reacts::None`

None, as while timed out, or in an archived thread it may not open
again.

## `Reacts::Existing`

Only add to a reaction someone added already, or take its own back,
as a Discord channel allows without Add Reactions.

## `Reacts::Any`

Add any reaction too.

## `ChannelMark`

What a Discord channel's icon shows besides its being text, voice, a
forum or a thread, as Discord's client draws it.

## `ChannelMark::private`

@everyone may not see it, or may not connect to a voice channel,
which a lock on the icon shows.

## `ChannelMark::age_restricted`

Age-restricted, which a warning sign on the icon shows.

## `MarkKind`

The kinds of Discord channel with an icon of their own.

## `MarkKind::Media`

A media channel, a forum of pictures and videos.

## `MarkKind::Rules`

The server's rules channel, whatever its kind.

## `RequestPreview`

A Discord message request's latest message, as the requests list shows it.

## `RequestPreview::text`

Plain text on one line, or what files it carries.

## `RequestPreview::at`

When it came, in Unix milliseconds.

## `MAX_FILES`

The most files one message carries, as Discord allows.

## `CustomStatus`

A Discord custom status: its text and emoji, and when it clears itself.

## `CustomStatus::emoji`

A Unicode emoji, or a custom emoji's name.

## `CustomStatus::emoji_id`

A custom emoji's id.

## `CustomStatus::expires_at_ms`

Unix milliseconds when it clears itself; none when it stays.

## `Playing`

The game the Discord account shows it plays.

## `Playing::started_ms`

When it started, in Unix milliseconds, when the game says.

## `FriendRequest`

A Discord friend request waiting for an answer.

## `FriendRequest::id`

Their Discord user id.

## `FriendRequest::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `FriendRequest::incoming`

Sent to this account, rather than by it.

## `FriendRequest::spam`

Discord took it for spam.

## `Blocked`

Someone the Discord account blocked, as the blocked list shows them.

## `Blocked::id`

Their Discord user id.

## `Blocked::username`

Their username, such as `ann`, when their name is a display name.
