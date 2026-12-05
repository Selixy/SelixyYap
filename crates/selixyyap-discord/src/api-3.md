# `api.rs` (3)

## `Api::ack`

Marks a channel read up to `message`, as the official client does
when a channel is on screen.

## `Api::ack_manual`

Marks a channel unread from the message after `message`, with
`mentions` of those after it calling on this account, as Mark Unread
in Discord's client does: a manual acknowledgement, which Discord
sends back as `MESSAGE_ACK` with `manual`.

## `Api::ack_bulk`

Marks channels read, each up to its message, in one request, as the
official client does for a whole server; at most [`ACK_BULK_LIMIT`].

## `Api::react`

Adds or removes this account's reaction; `emoji` is the emoji itself
or `name:id` for a custom one.

## `Api::remove_reaction`

Removes `user`'s reaction to a message, which takes Manage Messages
for anyone else's; `emoji` is as [`Self::react`] takes it.

## `Api::reactors`

Who reacted to a message with `emoji` (itself, or `name:id` for a
custom one), as user objects: up to `limit`, by user id, after the
user `after`. Super reactions aren't among them.

## `Api::vote`

Votes for `answers` of a message's poll in place of this account's
earlier vote; none takes the vote back.

## `Api::end_poll`

Closes this account's poll now. Discord sends the message again,
closed, as a MESSAGE_UPDATE.

## `Api::voters`

Who voted for `answer` of a message's poll, as user objects: up to
`limit`, at most 100, by user id, after the user `after`.

## `Api::open_dm`

Opens the DM with `user`, or finds the one already open; returns its channel id.

## `Api::create_group`

Makes a group DM with `recipients`, as adding friends to a one-to-one
DM does, which stays as it was; returns its channel id.

## `Api::add_recipient`

Adds `user` to a group DM.

## `Api::pin`

Pins a message to its channel's pinned messages, or unpins it.

## `Api::pins`

A channel's pinned messages, the latest pinned first: up to [`PAGE`].

## `Api::search`

Discord's answer to a search of messages, the newest first, from the
`offset`th; see [`crate::service::Found`]. With a server, it searches
the server, in the channels `params` names with `channel_id`, or all
of them; without one, the DM `channel`. `params` are the rest of the
query string, such as `content`, `author_id` and `has`, each name
repeated for several values, as Discord's client sends them.

## `Api::search_threads`

Discord's answer to a search of a channel's threads, as its client's
list of threads asks: the archived ones, the newest message first,
[`THREAD_PAGE`] from the `offset`th; or with a `name`, those of
either kind it matches.

## `Api::create_thread`

Starts a thread in `channel`, from its `message` or from none, with
`body` as Discord's client sends it; the thread's channel object.
Discord sends THREAD_CREATE, and adds this account to it.

## `Api::create_post`

Posts in a forum, as Discord's client does: a thread named `title`,
archiving after `archive_after` minutes of quiet, with the forum's
tags by id and a first message of `content` and uploaded files. The
post's channel object; Discord sends THREAD_CREATE and the message.

## `Api::post_data`

The first and newest messages of a forum's posts, and who started
them, by post: `{"threads": {id: {"first_message", ...}}}`. Discord's
client asks for at most [`POSTS_PER_ASK`] at a time.

## `Api::thread_member`

Joins a thread, or leaves it with `join` false, as Discord's client
does: a POST to join, though the docs say PUT, and `location` saying
where in the client, such as "Context Menu". Discord answers with
THREAD_MEMBERS_UPDATE.

## `Api::typing`

Shows others that this account is typing in `channel`.

## `Api::add_friend`

Sends `user` a friend request. `place` is where in Discord's client this
happens, which it tells Discord with each change to a relationship, such
as "User Profile" or "Friends".

## `Api::accept_friend`

Accepts the friend request `user` sent this account. Discord wants it
said that a stranger's request is welcome: one from someone with no
friend and no small server in common needs `confirm_stranger_request`,
and is refused with 80013 without it.

## `Api::add_friend_by_username`

Sends a friend request to whoever has `username`.

## `Api::gifs_trending`

The GIF picker's home: trending terms, each with a GIF, and trending GIFs.

## `Api::gifs_trending_gifs`

The GIFs trending now, for the picker's "Trending GIFs".

## `Api::gifs_search`

GIFs for `query`, as many as Discord gives at once.

## `Api::gifs_suggest`

Terms like `query` to search for instead.

## `Api::gif_select`

Tells the provider which GIF a search for `query` led to.

## `Api::user_settings`

The account's settings, `PreloadedUserSettings`, in base64.

## `Api::set_user_settings`

Replaces the top-level fields `settings`, base64
`PreloadedUserSettings`, holds, each whole.

## `Api::frecency_settings`

The account's second settings, `FrecencyUserSettings`, in base64.

## `Api::set_frecency_settings`

Replaces the fields `settings`, base64 `FrecencyUserSettings`, holds.

## `Api::connections`

The services linked to this account, as READY's `connected_accounts`.

## `Api::spotify_access_token`

A token for the linked Spotify account `id`, which Discord renews.

## `Api::remove_relationship`

Ignores a friend request, cancels one, or ends a friendship.

## `Api::block`

Blocks `user`, which ends a friendship or friend request with them.

## `Api::ignore`

Ignores `user`, or stops ignoring them: Discord hides their messages
and quiets their DMs, and they aren't told.

## `Api::set_friend_nickname`

Sets the nickname this account gives a friend, or clears it with an
empty one.
