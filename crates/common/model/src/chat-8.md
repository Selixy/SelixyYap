# `chat.rs` (8)

## `Reply::item`

The original message's item, to jump to it; none when it's gone.

## `Reply::color`

The author's role colour, where the network gives one.

## `Reply::tag`

The author's server tag, which Discord's quote shows after the name.

## `UsedCommand`

Who used which Discord app command a message answers, as the line
above it says.

## `UsedCommand::user`

Who used it, by name in the conversation, and their user id,
which opens their card.

## `UsedCommand::avatar`

The address of their avatar; see [`DiscordCommand::Pictures`].

## `UsedCommand::color`

Their role colour, where the network gives one.

## `UsedCommand::name`

The command as the line names it: `/name sub` for a slash command,
its name for one used from a person's or message's menu.

## `UsedCommand::slash`

A slash command, which clicking puts in the composer for its picker
to find: its name without the `/` or its subcommands.

## `UsedCommand::target`

The person a command from their menu was used on, by name.

## `ThreadLink`

A Discord thread a message leads to: the one started from it, or that
its notice names.

## `ThreadLink::room`

The thread's room id, which `application::Action::Open` opens.

## `ThreadLink::messages`

Its messages after the first, when SelixyYap knows.

## `ListedThread`

A Discord thread as a channel's list of its threads shows it.

## `ListedThread::room`

Its room id, which `application::Action::Open` opens.

## `ListedThread::joined`

This account is in it.

## `ListedThread::last`

The snowflake of its newest message, else its own: lists order by it.

## `ListedThread::active_ms`

When it was last active, in Unix milliseconds.

## `ListedThread::owner`

Who started it, as an archived thread's row says.

## `ListedThread::recent`

Its newest message, as an active thread's row shows it.

## `ListedThread::members`

How many are in it, as Discord counts them: up to 50.

## `ListedThread::member_avatars`

The avatars of a few of them.

## `ListedThread::tags`

A forum post's tags, by id, and whether it's pinned to the top.

## `ListedThread::replies`

Its messages after the first, as Discord counts them.

## `ListedThread::opened`

This account opened it, and has messages there to read.

## `ListedThread::created_ms`

When it started, in Unix milliseconds.

## `PostStarter`

A forum post's first message, as its card shows it.

## `PostStarter::text`

Its text on one line, mentions and custom emoji as text.

## `PostStarter::reaction`

The reaction most given, and how many gave it.

## `PostStarter::picture`

The address of its first picture, as a thumbnail, and whether it's a
spoiler.

## `PostStarters`

Forum posts' first messages, by room id; none where it was deleted.

## `ShownEmoji`

An emoji as a forum shows it on a tag or a reaction: a Unicode one's
text, or the address of a custom one's picture, with its name.

## `ForumTag`

A tag a Discord forum's posts may take.

## `ForumTag::moderated`

Only those who manage threads may give it.

## `ThreadPerson`

Someone a thread's row names.

## `ThreadPerson::color`

Their role colour, when they have one.

## `RecentMessage`

A thread's newest message, as its row shows it.

## `RecentMessage::text`

Its text on one line, mentions and custom emoji as text.

## `CustomEmoji`

A Discord custom emoji, which shows as `text` until its picture arrives.

## `CustomEmoji::text`

Its name between colons, such as `:pog:`, as message bodies and
reaction keys show it.

## `CustomEmoji::usable`

Whether this account may use it in the room it is looking at: Nitro
reaches every server's, and animated ones; without it, only the room's
own server's still ones. The emoji picker shows the others greyed, as
Discord's does.

## `CustomEmoji::picture`

The address of its picture; see [`DiscordCommand::Pictures`].

## `SearchHit`

A message a search found, and the room it's in.

## `Topic`

A Discord channel's topic, as its header shows it: Markdown with
mentions by name, as a message's body is.

## `EMOJI_PICTURE_SIZE`

The size custom emoji pictures are downloaded at: enough for text's emoji on
a doubled display, and for a message of nothing but emoji.

## `EmojiSet`

A server's custom emoji that this account may use where it's writing.
