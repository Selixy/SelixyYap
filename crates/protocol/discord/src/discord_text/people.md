# `people.rs`

Members and Invites in a Discord server's settings: searching its
members as Discord's client does, a chunk at a time, and listing,
revoking and pausing its invites. See "Members" and "Invites" in
docs/discord/server-settings.md.

## `INDEXING_RETRIES`

How many times Members asks again while Discord indexes the server, as
Discord's client does.

## `QUARANTINED`

Discord's member flags for a name, bio or server tag AutoMod
quarantined.

## `UNUSUAL_DMS_MS`

Unusual DMs count for two days after Discord last saw them.

## `command`

Searches members or acts on invites, or gives back any other command.

## `refused`

What an invites action answers when it fails.

## `list`

A server's invites, as Invites lists them.

## `members`

A chunk of members for `query`, asking again while Discord indexes the
server.

## `search_body`

Discord's `members-search` body for `query`: names and ids typed,
split at commas, in its `and_query`, as Discord's client sends them.

## `listed`

A found member as Members lists them, with their name here.
