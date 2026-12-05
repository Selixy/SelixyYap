# `server.rs`

What this account may do in a Discord server, and how the server notifies
it: what server, channel and member menus ask before offering a choice.
Each looks at the server the latest snapshot shares, rather than copying
roles and settings into every room or member.

## `place`

The Discord server and, for a room id, the channel or category a place
names: a server id or a room id.

## `Application::discord_place`

The Discord server a place names, its channel or category if it
names one, and this account's id.

## `Application::server_owner`

The user id of the owner of the Discord server a place is in, when
it's known.

## `Application::server_roles`

A Discord server's roles, highest first, without @everyone; empty for
a place that isn't one, or a server whose roles aren't known.

## `Application::may`

Whether this account may do what `permission` names in a Discord
server, by its server id, or in a channel or category of it, by its
room id, as its roles and the channel's overwrites say.

## `Application::may_use_external`

Whether the open room lets this account use another server's emoji or
stickers, as `permission` names them: anywhere outside a server, as a
DM is, and in a server's channel as its roles and overwrites say,
which Discord's client asks even of Nitro. Until the server's roles
are known, it may.

## `Application::may_in_server`

Whether this account may do what `permission` names in the Discord
server a place is in, whatever that channel's overwrites say, as
Discord's member menu asks for Manage Roles.

## `Application::outranks`

Whether this account outranks `user`, holding `roles`, in the Discord
server a place names, as kicking, banning, timing out, renaming or
changing the roles of someone requires; see
[`selixyyap_discord::ready::Server::outranks`].

## `Application::premium_tier`

The boost level of the Discord server a place names: 0 to 3.

## `Application::may_grant`

Whether this account may give `role` to someone, or take it, in the
Discord server a place names.

## `Application::notifications`

How a Discord server, by its server id, or a channel or category in
it, by its room id, notifies this account.

## `Application::category_of`

The room id of the category a Discord channel, by its room id, is
listed under, for the menu of the category's heading.

## `Application::server_notifications`

How a Discord server notifies this account, with its switches.

## `Application::change_notifications`

Asks Discord to change a server's, channel's or category's
notification settings; snapshots show it once Discord confirms it.
A server's own switches change only for a server, and only while
Discord is connected.

## `Application::preview_server`

Asks Discord what a server's card shows, for the card an emoji of it
opens: how many of its members are online, and whether Discover lists
it. A server's answer stands, so a card opened again asks nothing.

## `Application::show_server_preview`

Keeps what Discord said a server's card shows, for the cards that open
again, or says it didn't answer.

## `Application::open_server_tag`

Asks Discord for the profile of the server a tag is from, for the
tag's card, which loads until it answers; opened again after a
failure, it tries again. Discord's service answers from what it
fetched in the last minute, so a card opened again soon asks Discord
nothing.

## `Application::show_tag_server`

Keeps what Discord said of a tag's server, for its card. A failure
leaves what an earlier answer for the same server said.
