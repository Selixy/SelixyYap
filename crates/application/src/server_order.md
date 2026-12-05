# `server_order.rs`

Dragging servers and folders on the rail to move them, as Discord's
client has it: where a drop on a tile lands, who may be dragged, and the
server list that results. It is the account's own setting, so there is no
permission to hold.

## `ServerDrop`

Where a dragged server or folder lands, by the id of the server or folder
on the rail it lands by.

## `ServerDrop::Before`

Before the tile, or after it.

## `ServerDrop::Into`

Into the folder, last; onto a server outside any folder, it makes a
folder of the two.

## `ServerDrop::Archive`

Onto the Archives tile: the server is archived.

## `Application::server_draggable`

Whether the server or folder `id` of the rail may be dragged: any of
a Discord account's, while it's connected, and a large messenger
group at any time, since its place stays on this device.

## `Application::server_drop`

Where the server or folder `dragged` lands dropped on the tile
`onto`, in its lower half or its upper one, as Discord's client works
it out: the upper half puts it before the tile; the lower half puts
a server into the folder, or makes a folder with the server, and one
in a folder after its last server. None where it can't go.

## `Application::move_server`

Moves the server or folder `server` where `drop` says: the rail
shows it at once. The Discord servers' order goes to the account's
settings, which carry it to every client, with no other id in it;
the large groups' places stay on this device.

## `Application::server_list`

The rail's servers in order, a folder's together, the large messenger
groups among them.

## `listed`

Where the server or folder `id` is: its entry, and for a server its place
in it.

## `in_folder`

Whether the server or folder `onto` is a server in a folder.

## `may_drop`

Whether `dragged` may be dropped on `onto`, joining it (`combine`) or
beside it: not on itself, a folder only beside folders and servers
outside any, and a server joins only a folder or a server outside any.

## `discord_part`

The list as Discord is told it: its own servers only, with the folders
they leave empty gone, so no id of another network is ever sent.

## `group_places`

Where each large group of the list stands: after the server before it,
in its folder.

## `moved`

The list once `dragged` is dropped where `drop` says, with the folders
left empty gone and a server dropped on one outside any in a folder of
their own.

## `pluck`

Takes the server or folder `id` out of the list, a folder with its
servers; a folder it leaves empty stays until the list is tidied.

## `new_folder_id`

A folder's id as Discord's client makes one: a random number of 32 bits,
not one a folder has.
