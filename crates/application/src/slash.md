# `slash.rs`

The `/` picker in the composer and the app command being written there:
which commands fit the channel, the options as the person fills them, and
the checks Discord leaves to the client before a command goes. See
docs/discord/messages.md, "Apps' commands".

A command is written one option at a time. The composer's text is the
focused option's, so the draft of a room in command mode is that text,
never saved; Tab moves between options, and Enter runs the command once
every option passes its checks. docs.discord.food says these checks are
the client's alone ("This validation is client-side only").

The index is asked for only once the person types `/`, and kept, by
application/commands.rs, which also says which of its commands the person
may use; autocomplete only on a keystroke in an option that has it; a
command runs only on Enter, or from a menu's "Apps" (application/commands.rs).

## `ANSWERS_KEPT`

How many of an app's autocomplete answers a command being written keeps.

## `OPTION_SUGGESTIONS`

How many people, roles or channels an option offers at once.

## `Slash`

The picker and the command being written in a channel's composer.

## `Slash::query`

The room the picker is open in, and what follows the `/`.

## `Slash::dismissed`

The picker was closed with Escape; it stays closed until the draft
no longer starts with `/`.

## `Slash::command`

The command being written.

## `Slash::sent`

Commands sent, until their answers come.

## `SentCommand`

A command sent, which its channel shows as "Sending command…" until the
app's answer comes, or, when it failed, as why, with Retry.

## `SentCommand::interaction`

The interaction's id, which its answer names in
`interaction_metadata`, once Discord gave it.

## `SentCommand::failed`

Why it failed.

## `SENT_COMMAND`

What a command row's item starts with.

## `CommandDraft`

A command picked from the picker, with what was entered for its options.

## `CommandDraft::command`

The command as the index gives it, sent along with it.

## `CommandDraft::name`

Its name with its subcommand's, as "config set".

## `CommandDraft::path`

The subcommand group and subcommand chosen, outermost first.

## `CommandDraft::focused`

The option the composer writes.

## `CommandDraft::tried`

Enter was pressed with an option missing or wrong: every option shows
what's wrong with it, the required ones too.

## `CommandDraft::autocomplete`

The newest autocomplete asked, by nonce, with the option and the
text it asked for; older answers are dropped.

## `CommandDraft::answered`

The app's answers so far, by option and text, newest last: text
answered before isn't asked again, as Discord's client keeps them.

## `CommandDraft::suggested`

What the app suggested for the focused option.

## `CommandDraft::choices_dismissed`

The focused option's suggestions were closed with Escape.

## `OptionDraft`

An option of the command being written.

## `OptionDraft::spec`

The option as the index gives it.

## `OptionDraft::text`

What the composer shows for it: typed, or a choice's name.

## `OptionDraft::chosen`

The choice taken, by the text it put in, and its value.

## `OptionDraft::file`

A file for an attachment option.

## `OptionDraft::channels`

For a channel option with `channel_types`, the channels of those
types, by id, as the command was picked; none for any channel.

## `OptionDraft::shown`

What its pill shows: the text, or a file's name.

## `CommandRow`

A row of the list above the composer: a command the picker offers, or a
value the focused option may take.

## `CommandRow::app`

The app's name, for a command; nothing for a value.

## `CommandRow::icon`

The app's icon or the person's avatar, by address.

## `Suggestion`

A value an option may take, from its choices, the app's autocomplete,
or the people, roles and channels a mention would offer.

## `mention_id`

What a `<@id>`, `<@&id>` or `<#id>` mention points at.

## `number`

Numbers as Discord prints them: whole ones without a point.

## `AppState::command_draft`

The command being written in the selected room's composer.

## `AppState::slash_query`

The `/` picker is open over the selected room's composer, with what
follows the `/`.

## `AppState::option_suggestions`

The values the focused option may take, matching what was typed.

## `AppState::option_suggestions_among`

[`Self::option_suggestions`], with the people, roles and channels a
mention would offer worked out at most once into `known`.

## `AppState::option_value`

The option's value as `/interactions` takes it, none when it's
empty, or why it can't be sent. The wording is SelixyYap's: Discord's
own is not documented.

## `AppState::option_value_among`

[`Self::option_value`], with the people, roles and channels a
mention would offer worked out at most once into `known`.

## `AppState::option_errors`

What's wrong with each option, for its pill: a value that can't be
sent, or, once Enter was pressed, a required one left empty. The
people and roles an option may name are listed once for all.
