# `network.rs`

Which network a room is on, and what that network lets SelixyYap do there.
A room's id names its network: Discord's ids are built in
[`crate::discord`], the messengers' start with their prefix
(`wa:`, `ms:`, `ig:`, `li:`; see `bridges`), and every other id is
read as Discord's. Code that has
only an id reads it with [`Network::of`]; a [`crate::chat::ChatRoom`]
carries its network and capabilities, which the backend sets.

## `Network`

The network a room, a server or a call is on.

## `BRIDGED`

The messengers a sidecar carries, in the order the settings list them.

## `LARGE_GROUP`

A conversation of a bridged messenger with more participants than this is
a large group: the DM list leaves it out. They are to become servers one
day (see docs/bridges.md).

## `Network::of`

The network a room or server id names.

## `Network::is_bridged`

A messenger the sidecar carries, rather than Discord.

## `Network::syncs_archive`

The messenger keeps a conversation's archive on the account, so
archiving here archives there, and the other way: WhatsApp. The
others keep it on this device.

## `Network::leaves_groups`

The messenger lets this account leave a group or a community, which
the sidecar's `chat.leave` does: WhatsApp. For the others the library
gives no such request, so no menu offers it.

## `Network::prefix`

What its room ids start with, and what the sidecar calls it with the
colon taken off.

## `Network::from_sidecar`

The sidecar's name for a bridged network: its prefix without the colon.

## `Network::logo_name`

The file stem of the network's logo in the logos folder: its name in
lowercase.

## `Network::label`

The network's name as the person reads it.

## `Network::capabilities`

What SelixyYap can do in this network's rooms.

## `Capabilities`

What a room's network lets SelixyYap do there, for the UI to follow rather
than asking which network the room is on.

## `Capabilities::forward`

Messages can be forwarded into it, and from it, within its network.

## `Capabilities::spoilers`

Its messages hide text between `||` until clicked.

## `Capabilities::categories`

Its server lists channels under categories of its own.

## `Capabilities::dm_calls`

A DM or group DM has a call of its own.

## `Capabilities::pins`

A DM, group DM or server text channel lists its pinned messages.

## `Capabilities::search`

A DM's, group DM's or server text channel's messages can be searched.

## `Capabilities::group_dms`

Friends can be added to a DM, which makes a group of it, or to a
group DM.

## `Capabilities::threads`

A server text channel lists its threads, and threads start in it.
