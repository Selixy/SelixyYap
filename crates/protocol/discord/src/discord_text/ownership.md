# `ownership.rs`

Deleting a Discord server and giving it away, as its owner, as Discord's
client does: two-factor authentication confirms either when Discord asks;
without it, a code Discord emails confirms a transfer. See "Delete
Server and Transfer Ownership" in docs/discord/server-settings.md.

## `INELIGIBLE_OWNER`

Discord's code for a new owner who can't take over the server's
subscriptions.

## `command`

Deletes or gives away a server, or emails the code for it, or gives back
any other command.
