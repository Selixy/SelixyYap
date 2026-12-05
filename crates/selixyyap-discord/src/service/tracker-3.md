# `tracker.rs` (3)

## `Tracker::friend_list`

The friends by name, with what Discord says of each.

## `Tracker::blocked_list`

Those this account blocked, by name.

Under their name only when it's a display name.

## `Tracker::conversations`

DMs and group DMs, the latest conversation first. Each one the
last snapshot gave the same is shared with it.

## `Tracker::conversation_inputs`

A fingerprint of all [`Self::conversation`] reads, found as it
finds them, so the names it uses stay remembered.

## `Tracker::conversation`

A DM or group DM as the DM list shows it.

## `Tracker::learn_members`

`merged_members` lists members per guild, in the same order as `guilds`.

## `Tracker::next_quiet`

When the next thread this account is in goes quiet after `now`, or
its next timeout ends, in Unix milliseconds: a snapshot then stops
listing the thread under its channel, or gives back what the
timeout took.

## `Tracker::snapshot`

The account as it is now, but for [`Snapshot::listed`], which the
member lists know.

Mark what this account may do in each channel, reusing the servers
and marks the last snapshot published the same. Each moves from
the last snapshot's map to this one's with its id.

What the account may do stays while the server, its roles
and its timeout do.

A timeout in force takes what the account may do
away; a copy of the server carries it while it lasts.

What's left is of servers this account left.
