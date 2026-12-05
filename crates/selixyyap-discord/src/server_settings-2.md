# `server_settings.rs` (2)

## `GuildSticker::tags`

Its related emoji: a Unicode emoji, or a custom emoji's id.

## `GuildSticker::format`

Discord's `format_type`: 1 PNG, 2 APNG, 3 Lottie, 4 GIF.

## `GuildSticker::user`

Who uploaded it: a user, or, as the gateway has it, only an id.

## `parse_sticker`

A sticker from `GET /guilds/{id}/stickers`, its `POST` or `PATCH`, or
GUILD_STICKERS_UPDATE.

## `Role`

A role in full, as Roles in a server's settings shows and edits it.

## `Role::position`

Higher roles list first; @everyone is 0.

## `Role::color`

Its colour, 0 for none, and a gradient's second and third, which
SelixyYap keeps as they are.

## `Role::hoist`

Listed apart from online members.

## `Role::managed`

What gives the role, when not people: a bot, an integration or
boosting. Nobody grants it by hand.

## `Role::icon`

Its icon's address, or a Unicode emoji in its place.

## `Managed`

What manages a role, from its `tags`.

## `parse_role`

A role object from `GET /guilds/{id}/roles` or a GUILD_ROLE_* event.

## `Roles`

What Roles shows: a server's roles, how many members hold each, and
the boost level and features that decide what a role may have.

## `Roles::roles`

Highest first, @everyone last.

## `Roles::counts`

By role id; @everyone isn't counted.

## `parse_roles_page`

Roles from a server's guild object and Discord's member counts.

## `parse_roles`

A server's roles, highest first, @everyone last, as Roles lists them.
