# `app_commands.rs`

Apps' commands: the index of those a room offers, its server's or DM's
merged with the account's own. It's fetched only once the person types
`/` ([`DiscordCommand::CommandIndex`]); the service keeps each index
until Discord says it changed, so asking again for the same server
fetches nothing. See docs/discord/messages.md, "Apps' commands".

## `command`

Carries out an app command index command, or gives back any other.
