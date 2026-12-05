# `archive_folder.rs`

Discord has no archive of servers, so archiving one puts it in a server
folder named "Archives", always last in the account's list: the official
client shows them there, and here the folder isn't on the rail, its
servers are in the Archives screen. The folder is found by the id this
device kept, else by its name, and goes when it's empty.

## `ARCHIVE_FOLDER`

The name of the folder that holds the archived Discord servers.

## `AppState::is_archive_folder`

Whether a folder is the one that holds the archived servers.

## `AppState::in_archive_folder`

Whether a server sits in the archive folder.

## `Application::server_drop_archive`

What dropping the server `dragged` on the Archives tile does: it
archives, where it may be dragged at all.

## `Application::drop_archive`

Archives the server dropped on the Archives tile.

## `Application::discord_folder_archive`

Whether a Discord server is archived or to be, in the folder.

## `Application::archive_discord_server`

Archives a Discord server or brings it back, as the list of folders
Discord keeps for the account.

## `Application::migrate_archived_servers`

Puts what the device archived before in the folder, once the
account's servers are known, and drops from its set the servers the
folder holds.

## `Application::put_in_archive`

Adds a server to the archive folder of `list`, making the folder
when it has none.

## `Application::send_list`

Sends the list with the archive folder last and no empty folder.
