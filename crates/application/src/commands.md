# `commands.rs`

Apps' commands: the `/` picker in the composer, the options of the
command being written, and the commands a message's or a person's menu
offers. See docs/discord/messages.md, "Apps' commands".

The rules it keeps: the index is fetched only once the person types `/`
or opens a message's or a person's menu ([`DiscordCommand::CommandIndex`]), a server's is kept until
[`Event::CommandIndexChanged`], autocomplete is asked only on a
keystroke, and a command runs only on Enter or a menu choice.

This holds the open room's index ([`AppCommands`]) and says which of its
commands the person may use there ([`Application::slash_commands`],
[`Application::commands_for_target`]); the picker, the options and
running a command (application/slash.rs) build on it, and the "Apps"
submenus of a message's and a person's menu run theirs here.

## `AppCommands`

The open room's apps' commands, once the person typed `/` there.

## `AppCommands::asked`

The room whose index was asked for, until it comes.

## `AppCommands::kept`

A room and its index, merged from its server's or DM's and the
account's own; the service keeps the indexes themselves.

## `AppCommands::error`

Why the open room's index couldn't load.

## `AppCommands::index`

`room`'s index, once it came.

## `AppCommands::loading`

Whether `room`'s index was asked for and hasn't come yet.

## `SlashCommand`

A command the `/` picker offers: a command, or one of its subcommands.

## `SlashCommand::command`

The command's id in the index.

## `SlashCommand::path`

The group and subcommand names after the command's, if any.

## `SlashCommand::name`

As the picker shows it after `/`: `config set`.

## `SlashCommand::app_icon`

The address of the app's icon, if it has one.

## `CommandTarget`

Which "Apps" submenu a command is for: a message's menu, whose message
commands (`MESSAGE`, type 3) act on that message, or a person's, whose
user commands (`USER`, type 2) act on them.

## `Application::command_action`

[`Action::SlashQuery`], [`Action::PickCommand`],
[`Action::SetCommandOption`], [`Action::FocusCommandOption`],
[`Action::CloseCommand`], [`Action::RunAppCommand`] and
[`Action::AskAppCommands`].

## `Application::ask_command_index`

Asks for the open room's command index, unless it's kept or on its
way: the person just typed `/`, or opened a message's or a person's
menu, whose "Apps" lists its message or user commands.

## `Application::command_event`

[`Event::InteractionCreated`], [`Event::CommandIndex`],
[`Event::CommandIndexChanged`] and [`Event::AutocompleteChoices`].

## `Application::forget_command_index`

Drops the kept index if it's `guild`'s or a DM's, which may be with
one of its bots, or with none whichever it is, so the next `/` asks
again. Gives the room of one on its way, whose answer is dropped.

## `Application::slash_commands`

The slash commands the person may use in `room`, whose `query`
(what follows the `/`) starts their name or a word of it, in the
index's order; none until the index came.

## `Application::commands_for_target`

The message or user commands the person may use in `room`, for its
messages' or its people's "Apps" submenu, in the index's order; none
until the index came. Each is a [`SlashCommand`] without a path.

## `Application::offer_apps`

Puts "Apps" in the menu of `user`, seen from `room`, the open room,
when they're a Discord user and its index has user commands the
person may use there: before what's about how this account stands
with them, as Discord's has it.

## `Application::run_menu_command`

A message's or a person's "Apps" choice: runs `command` in the open
room on `target`, a message's item or a Discord user id, as one
written in the composer runs, with no options. A command the room
doesn't offer for that kind of target, or a message that isn't one
of Discord's own (sending, or only this account's), runs nothing.

## `Application::slash_command_spec`

A command `slash_commands` offered, as Discord's index gives it, to
send along with it, and the options of its subcommand, if it has one.

## `Application::command_place`

Where `room` is, as far as which commands the person may use there
goes: its server, roles and permissions, or who a DM is with, and
whether age-restricted commands are offered, as Discord's client
decides: only to an account allowed to see age-restricted content,
in a server's age-restricted channel or in an age-restricted server,
and in DMs when its settings offer them.
