# `discord_accounts.rs`

The Discord accounts saved on this device, for the backend: what the
account switcher lists, a switch to another one, signing one out.

## `announce`

Sends the saved accounts and the active one to the window.

## `switch`

Makes a saved account the active one, or keeps the one just added, and
moves Discord's files to its data folder (`Account::folder`). The
session before must have ended first.

## `forget`

Signs a saved account that isn't the active one out of Discord, from its
own login, and forgets it on this device. The active one signs out
through `DiscordCommand::Unlink`.

## `name`

Keeps the active account's name and avatar once it connected.
