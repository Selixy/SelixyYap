# `discord.rs` (2)

## `IndexedDm::voice`

Who was in its call.

## `Indexed`

One server's rooms, and what they were made from.

## `Indexed::source`

Compared by address: the server and its marks are each shared
between snapshots while they don't change.

## `Indexed::voice`

Who was in each of its voice channels with anyone in it, by channel
id, and when its session started.

## `Indexed::listed`

The member count of its channel whose list was on screen.

## `Indexed::viewing`

Its threads on screen, which list while they show.

## `Indexed::current`

Whether these rooms still show `server` in `snapshot`.

## `Index::rooms`

The DMs, then each server's rooms, as listed from the last snapshot.

## `Index::servers`

The servers, as listed from the last snapshot.

## `Index::update`

Lists `snapshot`, making again only the servers that changed; see
[`Self::rooms`] and [`Self::servers`].

## `Index::update_dms`

Lists the DMs of `snapshot`, making again only those that changed.

## `Index::update_into`

[`Self::update`], into lists that change only where they differ.

## `DISCORD_EPOCH`

Discord's epoch, in Unix milliseconds, from which snowflakes count.

## `listed_thread`

A thread of `server` with its `marks` as a list of its threads shows
it, naming people as `names` knows them; none for a channel that isn't a
thread.

## `thread_person`

Someone a forum's card or a list of threads names, as `names` knows
them in `server`; "Unknown" for someone it doesn't.

## `post_starter`

A forum post's first message, as its card shows it.

## `one_line`

Text on one line, its runs of space as one.

## `shown_emoji`

A forum's emoji as a tag or a card shows it.

## `forum_tags`

The tags a forum's posts may take, in its order.

## `read_item`

The item of the last message read in a channel, from its snowflake.

## `dm_room`

A DM or group DM as the DM list shows it.

## `server_rooms`

A server's channels to list, in Discord's order, and the server.

## `reacts`

What reacting `me` may do in a server's channel or thread, as Discord's
client decides apart from sending: nothing while timed out, unless the
owner or an administrator, or in an archived thread that's locked or
that `me` couldn't open again by sending in it; any reaction with Add
Reactions; and else only adding to those already there.

## `mark`

What a server channel's icon shows besides, as Discord's client marks
it: the rules channel above all, then its kind, and whether @everyone is
kept out of it or it's age-restricted.

## `thread_room`

A thread as it lists under `parent`, its channel's room.

## `Pictures`

Downloads server icons and avatars, and reports each as [`Event::Picture`].
Dropping it cancels the downloads.

## `Pictures::batches`

Counts the batches asked for, which take turns newest first.

## `PictureLoads`

Foreground and background share jobs by URL, as well as all their limits.

## `PictureLoads::buffers`

Both queues take the newest batch first, before reading any encoded
bytes and before decoding them respectively.

## `PictureLoads::failed`

The pictures that failed for good, which aren't tried again: Discord
said there is none, or what came doesn't decode. One that failed only
while Discord or the network was down is tried again when asked for.

## `Waiting`

A picture on its way: the batch it goes in, what calls it off, and where
to show it. A prefetch promoted to the foreground gains an event sender
and a newer batch without starting a second download.

## `Prefetch`

Only URLs are queued; a fixed number of workers owns the active jobs.

## `locked`

Locks `mutex`, through a poisoning: what it guards stays whole.

## `Turns`

Turns to download, the newest batch asked for going first, in its own
order: rows scrolled past wait behind those on screen now, which go top
to bottom.

## `TurnState::waiting`

With their batch, which can move to a newer one while it waits, in
the order they came.

## `TurnWaiter::identity`

A batch can be shared by several waits; cancellation names this wait
alone, even if another for the same batch has since been registered.

## `QueuedTurn`

Removes a queued wait as soon as its future is cancelled.

## `Turn`

A turn to download, passed on to the newest waiting when dropped.
An undelivered handoff can be disarmed without forgetting its Arc or
recursively returning the turn while its scheduler is locked.

## `Backoff`

When pictures may next be downloaded, shared by every download. Each
failure that may pass doubles the wait, from [`FIRST_WAIT`] to
[`LAST_WAIT`], and a download that works ends it, so a CDN in trouble
hears from SelixyYap rarely rather than once per picture.

## `Backoff::until`

When downloads may go again, if not yet at `now`.

## `Backoff::failed`

A download begun at `started` failed at `now`, and may work later.
One begun before the wait it would set, alongside the download that
set it, leaves the wait as it is.
