# `commands.rs`

Apps' commands, as Discord's application command indexes list them: a
server's, the DM with a bot's, and those of the apps this account
installed for itself. See docs/discord/messages.md, "Apps' commands", and
<https://docs.discord.food/interactions/application-commands#application-command-index-object>.

An index is fetched only once the person types `/` or opens a menu with
Apps (see [`crate::service::Discord::command_index`]), and kept until
Discord's client would count it out of date ([`Stale`]): then the next use
fetches it again. One that couldn't be had isn't asked for again for
[`RETRY_AFTER`]. Nothing here asks ahead or on its own.

## `CHAT_INPUT`

`CHAT_INPUT`: a command typed after `/`.

## `USER`

`USER`: a command a person's menu offers under Apps.

## `MESSAGE`

`MESSAGE`: a command a message's menu offers under Apps.

## `PRIMARY_ENTRY_POINT`

`PRIMARY_ENTRY_POINT`: an app's way to start its Activity.

## `option`

The kinds of a command's option, by its `type`.

## `USE_APPLICATION_COMMANDS`

`USE_APPLICATION_COMMANDS`, which a server's commands need in a channel.

## `GUILD_INSTALL`

`GUILD_INSTALL` and `USER_INSTALL` among a command's `integration_types`.

## `KEPT`

The most indexes kept: a few servers' and DMs' besides this account's.
The one used longest ago goes first.

## `RETRY_AFTER`

How long an index that couldn't be had isn't asked for again, as
Discord's client waits.

## `BUILDING_TRIES`

How often an index Discord is still building (a 202) is asked for, and
how long apart, as Discord's client asks.

## `Context`

Where a command may be used, as a command's `contexts` list them.

## `Context::Guild`

A server's channel.

## `Context::BotDm`

The DM with the app's own bot.

## `Context::PrivateChannel`

Any other DM or group DM.

## `CommandIndex`

An application command index, or several merged: the apps and their
commands. Each is shared with the index it came from.

## `CommandIndex::version`

The index's version, which GUILD_APPLICATION_COMMAND_INDEX_UPDATE
names when it changed.

## `CommandIndex::installed_here`

The apps installed where the commands are used: those of the
server's or the DM's index, rather than only this account's.

## `CommandApp`

An app a command index lists.

## `CommandApp::icon`

Its icon's hash, for `/app-icons/{id}/{icon}.png`.

## `CommandApp::bot_id`

Its bot's user id: a DM with that user is the app's [`Context::BotDm`].

## `CommandApp::permissions`

Who may use its commands in the server, unless a command says
otherwise.

## `Permissions`

Who may use an app's commands, or one command, in a server: this
account's own override, its roles' (the server's id for @everyone) and
the channels' (the server's id less one for all of them).

## `Command`

A command as an index gives it, with the entry itself in `raw`, which
`POST /interactions` takes whole in `data.application_command`.

## `Command::kind`

[`CHAT_INPUT`], [`USER`], [`MESSAGE`] or [`PRIMARY_ENTRY_POINT`].

## `Command::name`

In Discord's locale: the index sends `name_localized` as `name`.

## `Command::default_member_permissions`

The permissions, as a decimal string, a member needs to use it in a
server; `"0"` leaves it to administrators.

## `Command::contexts`

Where it may be used. With none, as an older command made it:
servers and its bot's DM, unless `dm_permission` is false.

## `Command::nsfw`

Age-restricted.

## `Command::user_installed`

From this account's own index, `/users/@me`, rather than the
place's: a server's permissions don't apply to it if it's installed
for the account (`integration_types` has `USER_INSTALL`).

## `Command::raw`

The entry as Discord sent it, which Discord's client sends back
as it came.

## `CommandOption`

A command's option, or a subcommand or group of them with theirs.

## `CommandOption::kind`

See [`option`].

## `CommandOption::options`

A subcommand's options, or a group's subcommands.

## `Choice`

One of the values an option takes, by the name it shows.

## `Choice::value`

A string, an integer or a number, as the option's kind.

## `Variant`

A command as the `/` picker lists it: a command without subcommands, or
one subcommand of it, with its options.

## `Variant::path`

The group and subcommand names after the command's, as the options
of `POST /interactions` nest them.

## `Variant::name`

What the picker shows after `/`: `config set`.

## `Command::to_json`

The command as Discord's index gave it.

## `Command::variants`

The command itself, or each of its subcommands, groups' included, in
Discord's order.

## `Place`

Where this account is about to use a command, as far as which ones it
may use goes.
