# `ready.rs` (3)

## `Thread::level`

Which of its messages notify this account, from its thread member's
flags; none for its channel's.

## `Thread::messages`

Its messages after the first, as Discord counts them.

## `Thread::last_message`

The snowflake of its newest message, or 0 before it has one.

## `Thread::archive_after`

How many minutes of quiet archive it, from its `auto_archive_duration`;
0 when Discord didn't say.

## `Thread::archive_changed`

When it was last archived or opened again, in Unix milliseconds, from
its `archive_timestamp`; 0 when Discord didn't say.

## `Thread::members`

How many are in it, as Discord counts them: up to 50.

## `Thread::member_preview`

A few of those in it, by user id, as Discord picks them: the first
[`MEMBER_PREVIEW`], which a list of threads shows.

## `Thread::tags`

A forum post's tags, by id, and whether it's pinned to the top.

## `Thread::recent`

Its newest message, as a list of threads shows it, while SelixyYap knows
it: Discord sends it with a server's active threads, and SelixyYap follows
the messages that come after.

## `Recent`

A thread's newest message, as a list of threads shows it.

## `Recent::id`

Its snowflake.

## `Recent::author`

Its author, by user id.

## `Recent::content`

Its text in Discord's markup, cut to [`RECENT_TEXT`] bytes.

## `RECENT_TEXT`

How much of a thread's newest message SelixyYap keeps: more than a list's
row shows on one line.

## `MEMBER_PREVIEW`

How many of a thread's members SelixyYap keeps, as a list of threads shows
their avatars.

## `member_preview`

The first [`MEMBER_PREVIEW`] ids of a `member_ids_preview`.

## `Recent::of`

A message object as a thread's newest message; none for one without
an author.

## `snowflake`

A snowflake as a number; 0 for none.

## `THREAD_ALL_MESSAGES`

Thread member flags that choose its notifications.

## `Thread::join`

Takes this account's thread member object: it's in the thread, and
these are its settings there.

## `Thread::leave`

This account left it, or was taken out.

## `Thread::sent`

Takes in a message sent in it, which is its newest.

## `Thread::quiet_at`

When the thread `id` goes quiet, in Unix milliseconds: its
[`Thread::archive_after`] after its newest message, its start or its
last archiving or opening, whichever came last. Discord's client
stops listing a thread under its channel then, unless it's unread,
mentions this account or is on screen, rather than wait for Discord
to archive it. Never for a thread without an archive duration.

## `Placement`

Where a channel or category goes in its server's list: its position,
and for a channel moving to another category, that category, none for
none.

## `Category::overwrites`

Who may see and manage it, as a channel's overwrites say.

## `Access`

What an account may do in a channel.

## `Access::Join`

Connect to a voice channel, or send in a text channel.

## `Access::Locked`

Visible but closed: a voice channel shows a lock, as in Discord, and a
text channel can only be read.

## `Access::Hidden`

Hidden from this account by the server's permissions.

## `Deletes`

Whose messages an account may delete in a channel, as Discord's client
offers it.

## `Deletes::Own`

Its own, as in a DM.

## `Deletes::Any`

Anyone's, with Manage Messages.

## `Deletes::None`

None: the channel is an archived thread it may not open again.

## `Deletes::allow`

Whether `me` may delete `message`: it's theirs, or answers their
command, unless they may delete anyone's; and Discord lets it be
deleted at all.

## `PRIVATE`

Where DMs and group DMs sit in place of a server, as in Discord's links.

## `Private`

A DM or group DM.

## `Private::name`

A group DM's own name, if it was given one.

## `Private::icon`

The address of a group DM's icon, if it has one.

## `Private::recipients`

Everyone in it besides this account.

## `Private::owner`

Who made a group DM, whom its member list crowns.

## `Private::request`

A message request: someone outside this account's DMs wrote, and it
waits to be accepted or ignored.

## `Private::spam`

A request Discord thinks is spam.

## `private_channel`

A DM or group DM, or a message request, from a channel object.
