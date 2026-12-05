# `group_servers.rs`

Large groups of other messengers as servers: each is a server of one
channel, its own conversation, on the rail beside Discord's. Where the
rail puts them, and how each notifies, stay on this device; nothing
of them reaches Discord. See docs/bridges.md.

## `DEFAULT_LEVEL`

What a group server's notifications follow until the person chooses,
as Discord's client does for a large server: only the mentions.

## `GroupPlace`

Where a group server sits among the rail's servers: after the server
whose id it names (none, at the very start), and in the Discord folder
of that id, if any.

## `Entry`

One entry of the rail's list, with its servers, shared.

## `AppState::group_level`

How the large group `id` notifies.

## `Application::group_servers`

The communities and the large groups outside any as servers, in the
order of their ids, shared with the earlier list where nothing
changed. A community's server holds its groups in the order the
messenger gives, the announcement group among them as that order has
it; the community itself is no channel.

## `Application::settle_places`

The rooms as the lists place them: a group whose community is not
among them stands alone, and what leaves the DM list is no DM.

## `Application::group_server_of`

The group server a room belongs to: its own, or its community's.

## `Application::group_server`

Whether `id` names a listed group server.

## `Application::group_silences`

Whether the group's notification settings hold this message back.

## `Application::group_server_choices`

What a group server's menu offers: reading it, its notification
levels, then its id.

## `Application::leave_group_choice`

Leaving a group server: its group, or its community with its groups,
where its messenger lets this account.

## `Application::group_notifications`

How a group server notifies, as a server's menu shows it.

## `Application::set_group_layout`

Takes the places and levels this device kept; the lists show them
again only when they differ, so the preview's lists stay.

## `Application::change_group`

Changes a group server's level, which only this device holds.

## `merge`

The Discord servers with the group servers placed among them, as their
places say; a group with no place, or whose place is gone, comes last.

## `put`

Puts `group` where its place says, if that is known yet: false while the
server it follows is another group still waiting, or is not listed.
