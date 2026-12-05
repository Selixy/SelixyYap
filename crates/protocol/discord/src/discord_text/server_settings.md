# `server_settings.rs`

A Discord server's settings: fetching a page as it opens, reading a
picture chosen for the server, and saving what changed; and the
two-factor prompts Discord asks of moderation and of the settings. See
"Server settings" in docs/discord/server-settings.md.

## `ICON`

A server icon as Discord's client crops it, and its preview at the
size Server Profile shows it.

## `BACKGROUND`

A banner and an invite background, 16 by 9 as Discord recommends them,
and their previews at the size Boost Perks shows them.

## `ROLE_ICON`

A role icon, square, well over the 64 pixels Discord recommends and
under its 256 KB, and its preview at the size the editor shows it.

## `command`

Carries out a command about a server's settings or a two-factor prompt,
or gives back any other.

## `bans`

Does what Bans asked, and says how it went.

## `ban`

A ban as Bans shows it: the user's display name, with their username
under it, or their username alone.

## `discord_method`

A prompt's method as the Discord service names it.

## `method`

A method of a prompt's as SelixyYap names it.

## `guild_settings`

A server's settings as SelixyYap shows them.

## `guild_body`

What Discord's client sends for a change to Engagement or Boost Perks,
for `PATCH /guilds/{id}`: only what changed.

## `profile_body`

What Discord's client sends for a change to a server's profile, for
`PATCH /guilds/{id}/profile`: only what changed.
