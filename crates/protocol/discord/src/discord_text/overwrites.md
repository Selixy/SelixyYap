# `overwrites.rs`

A channel's overwrites, as its settings' Permissions page changes them,
and the names of the members they're for. See "Channel settings" in
docs/discord/server-settings.md.

## `command`

Carries out [`DiscordCommand::ChangeOverwrites`] and
[`DiscordCommand::OverwriteNames`], or gives back any other command.

## `change_overwrites`

Has Discord make a change to a channel's overwrites, as Discord's client
sends it.
