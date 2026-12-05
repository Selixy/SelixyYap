# `service.rs` (11)

## `SOUND_FILE_LIMIT`

Discord takes sounds up to 512 KiB.

## `server`

The server a channel is in, or none for DMs.

## `some`

Whether a request body has any fields to send.

## `DO_NOT_DISTURB`

The status that silences notifications, as [`Snapshot::presence`] gives it.

## `SEARCH_TIMEOUT`

How long a member search waits for Discord.

## `now_ms`

Unix milliseconds now.

## `keep_favorite_gifs`

Keeps the favourite GIFs on disk, off the async threads.

## `parse_bans`

The bans in a list of them, skipping any without a user.

## `overwrite_body`

An overwrite as Discord's client sends it: type 0 for a role and 1 for
a member, and the bits as decimal strings.
