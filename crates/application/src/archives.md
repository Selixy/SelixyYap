# `archives.rs`

Archiving servers, channels and DMs, from every source, and the list the
Archives screen shows. A messenger that keeps the archive on its account
(`Network::syncs_archive`, WhatsApp) archives there too and takes in what
the phone archives; a Discord server goes in a folder "Archives" of the
account (`archive_folder.rs`); everything else is archived on this device
only, in `layout.json`. An archived item leaves its list, unless it's
open, and stays archived when a message arrives, as WhatsApp's default does.

## `ArchivedKind`

What an archived item is.

## `ArchivedItem`

One row of the Archives screen.

## `ArchivedItem::server`

The server a channel belongs to.

## `AppState::room_archived`

Whether a room is archived, here or on its messenger.

## `AppState::is_archived`

Whether a server or a room is archived, by id.

## `AppState::archive_hides`

Whether the lists leave a room out: archived, and not open.

## `AppState::server_hidden`

Whether the rail leaves a server out: archived, and not open.

## `AppState::archived_items`

Everything archived, servers first, then channels, then DMs, each by name.

## `Application::archive`

Archives or brings back a server, a channel or a DM. A room of a
messenger that syncs the archive tells it, and shows the change at
once; the rest goes in this device's set.

## `Application::leave_archived`

What was open goes when it's archived.
