# `frecency.rs`

The servers and channels this account uses, as Discord's client counts
them to rank places: `FrecencyUserSettings.guild_and_channel_frecency`,
in the second settings protobuf, a map from a server's or channel's id to
a `FrecencyItem`. Discord's client ranks from the uses alone, working
the item's `frecency` and `score` out again. The same protobuf keeps the
account's favourite emoji and the emoji it uses, which every client of
the account shares.

## `EMOJIS`

`FavoriteEmojis.emojis` and `EmojiFrecency.emojis`, which both emoji
frecencies use.

## `KEY`

A map entry's key and value.

## `TOTAL_USES`

`FrecencyItem`'s fields.

## `Uses`

How often a place was used: in all, and when lately.

## `Uses::recent`

Unix milliseconds, oldest first; Discord's client keeps ten.

## `read_places`

The places used, by server or channel id, in base64 `FrecencyUserSettings`
as GET `/users/@me/settings-proto/2` or USER_SETTINGS_PROTO_UPDATE carries
them; `None` when they don't say, as a partial update may not.

## `read_uses`

A `FrecencyItem`'s uses, the recent ones oldest first.

## `Emojis`

The account's favourite emoji and the emoji it uses, in messages and in
reactions, each a custom emoji's id or a Unicode emoji's Discord name, such
as `skull_crossbones`; `None` for one the settings leave out, as a partial
update does when it didn't change.

## `Emojis::favorites`

In the order the account favourited them.

## `read_emoji_uses`

An `EmojiFrecency`'s emoji and their uses.

## `read_emojis`

The favourite and used emoji in base64 `FrecencyUserSettings`, as for
[`read_places`]; `None` when it has none of them.

## `MOST_FAVORITE_EMOJIS`

The most favourite emoji Discord's client keeps.

## `write_favorite_emojis`

The favourite emoji, each a custom emoji's id or a Unicode emoji's Discord
name, as base64 `FrecencyUserSettings` holding only them, which a PATCH of
`/users/@me/settings-proto/2` puts in place of the old.
