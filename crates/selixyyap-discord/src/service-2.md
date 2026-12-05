# `service.rs` (2)

## `FriendRequest::incoming`

Sent to this account, rather than by it.

## `FriendRequest::spam`

Discord took it for spam.

## `BlockedUser`

Someone this account blocked, as the blocked list shows them.

## `BlockedUser::username`

Their username, such as `ann`, when their name is a display name.

## `Friend`

A friend as the friends list shows them.

## `Friend::name`

The nickname this account gave them, else their name.

## `Friend::decoration`

The address of the decoration they wear around their avatar.

## `Friend::nickname`

The nickname this account gave them.

## `Friend::since`

When they became friends, in Unix milliseconds, from the
relationship's `since`.

## `Friend::presence`

Whether they're around and their custom status or what they're doing,
when Discord says. Not saved, since it's stale by the next start.

## `Person`

Someone this account can start a DM with.

## `Person::friend`

A Discord friend, rather than someone known from a server or a message.

## `ThreadPage`

A page of a channel's list of threads, in the order Discord gave it:
each has [`ready::Channel::thread`], and its access set, and those this
account may not see are left out.

## `ThreadPage::more`

Discord has more after these.

## `ThreadPage::starters`

In a forum, each post's first message, by post, as its card shows
it; none where it was deleted.

## `Starters`

Forum posts' first messages, by post id; none for one deleted.

## `Reactor`

Someone who reacted to a message, as a list of them shows them.

## `Reactor::name`

Their name where the message is: a server nickname, a display name
or a username.

## `Reactor::me`

It's this account.

## `Found`

Messages a search found: one page, the newest first, and how many it
found in all.

## `SEARCH_PATIENCE`

The longest a search waits in all while Discord indexes what it
searches, asking again as often as Discord says.

## `index_wait`

How long to wait before searching again, as Discord's answer that it's
still indexing asks, or `None` once that would wait past
[`SEARCH_PATIENCE`] in all.

## `DEFAULT_ARCHIVE`

How many minutes of quiet archive a thread, unless its channel says.

## `INDEX_NOT_READY`

Discord's answer to a search of a DM it hasn't indexed yet.

## `Snapshot`

What the account looks like now. [`crate::cache`] keeps all but the live
parts, the connection and voice, to show on the next start.

## `Snapshot::servers`

Each server and this account's marks in it, each shared between
snapshots while unchanged, so a change of the marks alone copies
none of the server.

## `Snapshot::folders`

The folders in the account's server list. Their servers sit together
in [`Self::servers`], in the folder's order.

## `Snapshot::conversations`

DMs and group DMs, the latest conversation first. Each DM, and each
list of people below, is shared between snapshots while it stays the
same.

## `Snapshot::friends`

The account's friends, by user id.

## `Snapshot::friend_list`

The same friends by name, as the friends list shows them.

## `Snapshot::blocked`

Those this account blocked, by user id. Their messages show collapsed,
and they don't notify.

## `Snapshot::blocked_list`

The same people by name, as the blocked list shows them.

## `Snapshot::ignored`

Those this account ignores, by user id.

## `Snapshot::presence`

This account's status: `online`, `idle`, `dnd` or `invisible`.

## `Snapshot::custom_status`

This account's custom status, until it ends.

## `Snapshot::show_game`

Whether this account shares the game it plays, as its settings say:
not before Discord has said.

## `Snapshot::status_settings`

The settings' `status` as Discord last sent it, its protobuf bytes:
what this account's next change to it starts from. Not kept, as
READY sends it again.

## `Snapshot::display`

What the settings say of the display: the UI density, the time
format, how messages show and when pictures move.

## `Snapshot::appearance_settings`

The settings' `appearance` and `text_and_images` as Discord last sent
them, which a change to the display starts from.

## `Snapshot::developer_mode`

Whether the account's settings turn Developer Mode on: not before
Discord has said.

## `Snapshot::privacy`

The privacy settings as Discord last sent them. Not kept, as READY
sends them again.

## `Snapshot::playing`

The game this account shows it plays now.

## `Snapshot::own_activities`

What this account shows it's doing, here and on its other devices, as
its own profile shows it.
