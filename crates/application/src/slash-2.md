# `slash.rs` (2)

## `takes`

Whether a mention candidate fits a user, role, mentionable or channel
option: a channel option with `channel_types` takes the channels of
those types.

## `Application::command_heading`

What the picker says above `rows`, [`Self::command_rows`]'s, or in
their place: what it lists, that the commands are on their way, or
why they aren't.

## `Application::command_rows`

The rows the list above the composer shows: the commands the picker
offers, or the values the focused option may take.

## `Application::slash_draft`

The selected room's draft changed: opens or follows the `/` picker,
or, with a command being written, changes its focused option. Gives
back `None` when the draft is the composer's ordinary text.

## `Application::named_command`

The command whose whole name `query` starts with, followed by a
space, and what follows the space. The longest name wins, so
`config set` over `config`.

## `Application::slash_open_in`

The `/` picker is open in `room`.

## `Application::follow_slash`

The draft is `/` and `query` after it: the picker follows it, and
the room's commands are asked for unless they're kept or on their
way.

## `Application::slash_query_action`

[`Action::SlashQuery`]: as typing `/` and `query` would.

## `Application::slash_autocomplete`

[`Event::AutocompleteChoices`]: the app's suggestions for the focused
option, if they answer the newest keystroke.

## `Application::pick_command`

[`Action::PickCommand`]: a command the picker offers, which the
composer then writes, or a value for the focused option.

## `Application::write_command`

Starts writing `picked` in `room`'s composer, its options as pills.

## `Application::focus_option`

[`Action::FocusCommandOption`]: the composer writes that option.

## `Application::edit_option`

The composer's text changed with a command being written: it's the
focused option's, and an option with autocomplete asks the app.

## `Application::search_option_members`

A server's members named as typed in a user or mentionable option,
asked of Discord as a mention's are, since a server lists only some:
unless the option already offers enough, or that was asked.

## `Application::set_command_option`

[`Action::SetCommandOption`]: a file for an attachment option, or
text for any other, as typed.

## `Application::close_command`

[`Action::CloseCommand`]: Escape closes the list above the composer,
then stops writing the command; with `back`, as Backspace in an
empty first option, the command's name goes back in the composer.

## `Application::run_written_command`

Enter with a command being written: it runs when every option can
be sent and none required is missing; otherwise each pill says
what's wrong, and the first wrong one takes the composer.

## `Application::start_command`

Sends `run`, from `app_name`'s app, and shows it as sending until
its answer comes: a command written in the composer, or one chosen
from a menu's "Apps".

## `Application::send_command`

Sends the sent command at `index`, again for a retry, with a new
nonce, and shows it as sending.

## `Application::retry_command`

Retry on a command that failed, by its row's item.

## `Application::cancel_command`

Cancel on a command that failed: its row goes.

## `Application::command_created`

[`Event::InteractionCreated`]: the id its answer will name.

## `Application::command_answered`

Discord's word on the command `nonce`: answered, when its row goes,
or failed with `failure`, or neither in time when `settled`.

## `Application::show_sent_commands`

Puts the open room's sent commands under its messages, and lets go
of those whose answer is among them.

## `with_rows`

`messages` with the command rows `rows` in place of those it had.

## `nest`

Wraps a command's options in its subcommand and group, as
`/interactions` takes them: `[{type: 1, name: "set", options: [...]}]`.
