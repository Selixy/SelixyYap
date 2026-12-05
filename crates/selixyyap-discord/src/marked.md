# `marked.rs`

What a snapshot marks on each server for this account: what it may do in
each channel, mutes, unread state and notification settings. The marks
sit beside the server rather than in a copy of it, so a server stays
shared with the service while only its marks change.

## `MarkedServer`

A server as a snapshot lists it, with this account's marks beside it.
The cache saves the marks in the server's own object.

A server with no marks: those a cache from before them reads as.

## `ServerMarks`

What's this account's in a server.

## `ServerMarks::muted`

Muted in the account's notification settings.

## `ServerMarks::roles`

This account's roles there.

## `ServerMarks::notifications`

This account's notification settings there, shared with the
service's while unchanged.

## `ServerMarks::suppress_everyone`

The notification settings keep @everyone and @here, and role
mentions, from calling on this account.

## `ServerMarks::channels`

Each text channel's, each voice channel's, then each thread's, in
the server's order.

## `ChannelMarks`

What's this account's in a channel or thread.

## `ChannelMarks::access`

What this account may do there.

## `ChannelMarks::mention_everyone`

This account may mention @everyone, @here and every role there.

## `ChannelMarks::muted`

Muted, directly or through its category.

## `ChannelMarks::unread`

Messages this account hasn't read.

## `ChannelMarks::mentions`

Unread messages that mention this account.

## `ChannelMarks::last_read`

The snowflake of the last message this account read there, or 0.

## `ChannelMarks::quiet`

A thread gone quiet; see [`crate::ready::Thread::quiet_at`].

## `ChannelMarks::opened`

A thread this account has a read state of its own in: it opened or
joined it. A forum post it never opened shows as new, rather than
unread.

## `MarkedChannel`

A channel or thread of a [`MarkedServer`], with its marks.

## `ServerMarks::channel_mut`

The marks of `server`'s channel or thread `id`, filling in the
defaults for any channel these marks don't have yet; for tests and
tools.

## `MarkedServer::marked`

`server` with the marks `channel` gives each of its channels and
threads, and `marks`' own; for tests and tools.

## `MarkedServer::at`

The marks of the channel at `at` in [`ServerMarks::channels`]; the
defaults where a cache from before marks were kept apart has none.

## `MarkedServer::text_channels`

Its text and announcement channels, in Discord's order.

## `MarkedServer::threads`

See [`Server::threads`].

## `MarkedServer::channels`

Its text channels, voice channels and threads.

## `MarkedServer::channel`

A text or voice channel, or a thread, by id.

## `MarkedServer::follows_only`

Whether the channel list lists only the channels this account
follows, as Discord's client lists them: Show All Channels turned
off, which it heeds only in a Community server.

## `tests::a_cache_from_before_has_its_servers_unmarked`

Saved now, the marks come back.
