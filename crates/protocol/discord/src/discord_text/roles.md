# `roles.rs`

Roles in a Discord server's settings: the page as it opens, saving its
draft, and what Discord's client does at once, as its requests go. See
"Roles" in docs/discord/server-settings.md.

## `command`

Carries out a [`DiscordCommand::RoleAction`], or gives back any other
command.

## `act`

Makes, copies or deletes a role, as Discord's client does, then gives
the page as it stands, opening the role made.

## `save`

Saves Roles' draft: the order, then the open role.

## `page`

Roles as Discord sent them.

## `detail`

A role as Roles shows it, held by `members`.

## `colors`

A role's colours as Discord's client sends them.

## `role_body`

What Discord's client sends to save a role, for `PATCH
/guilds/{id}/roles/{role}`: every field, permissions as a decimal
string, and the icon only when it changes.

## `member`

A member as Manage Members and Add Members list them.

## `holders`

The members holding a role, by name.

## `changed_holders`

Sends a role's members after giving it to some or taking it from one,
and how many hold it now; or why the change didn't go.
