# `guild.rs`

A server's preview: what its card shows, such as the count of its members
who are online and whether Discover lists it. Discord's client asks for it
with `GET /guilds/{guild.id}/preview`; see
https://docs.discord.food/resources/guild. A server tag's card asks for the
server's profile instead, with `GET /guilds/{guild.id}/profile`; see
https://docs.discord.food/resources/discovery.

## `Preview`

What a server's card shows of it.

## `Preview::guild`

The server, by its id.

## `Preview::icon`

The address of its icon, if it has one.

## `Preview::members`

How many members it has, and how many of them are online, when Discord
counts them: it does for a server this account is in, and for one
Discover lists.

## `Preview::discoverable`

Discover lists it, as the features it lists say.

## `Preview::of`

The preview of a partial guild object, as the endpoint answers it.

## `Profile`

What a server tag's card shows of the server it's from.

## `Profile::icon`

The address of its icon, if it has one.

## `Profile::description`

What it says of itself; empty without it.

## `Profile::members`

How many members it has, and how many of them are online, when Discord
counts them.

## `Profile::of`

The profile of server `guild`, as `GET /guilds/{guild.id}/profile`
answers it; none for an answer without a name.
