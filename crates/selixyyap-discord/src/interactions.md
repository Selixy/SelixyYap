# `interactions.rs`

Using a bot's message components and forms, and apps' commands, as this
account, as Discord's client does: the bodies of `POST /interactions`,
which application a bot message's controls belong to, and what a failed
interaction's reason says. See docs/discord/messages.md, "Bots' buttons,
menus and forms" and "Sending apps' commands".

Every interaction starts from something the person did, a click, a
submit, a command sent or a keystroke in an autocompleted option: nothing
here retries or sends one on its own.

## `UNANSWERED`

How long an interaction stays pending without a word from the gateway,
once Discord took the request. Discord itself fails one whose app doesn't
answer in 3 seconds; this covers a gateway that dropped the answer, as
across a reconnect.

## `AUTOCOMPLETE_PAUSE`

How long typing in an autocompleted option pauses before the app is
asked again for its choices, as Discord's client debounces it: the first
keystroke asks at once, the others once typing stops for this long.

## `CHAT_BAR`

Where Discord's client says a command comes from: docs.discord.food lists
`slash_ui` as "executed from the chat bar", and the client sends it for a
command chosen from a message's or a person's menu too.

## `ATTACHMENT`

The application command option type of a file.

## `Interaction`

A use of a bot's control or form, as SelixyYap sends it.

## `Interaction::Component`

A button clicked or options picked in a select menu under a message.

## `Interaction::guild`

None in a DM.

## `Interaction::message_flags`

The message's flags, which Discord's client sends with it.

## `Interaction::application`

The message's `application_id`, or else its author's id, which a
bot's user shares with its app, as Discord's client sends it.

## `Interaction::component_type`

2 for a button, 3 and 5-8 for the select menus.

## `Interaction::values`

The options picked, for a select menu.

## `Interaction::Modal`

A form a bot opened, submitted.

## `Interaction::id`

The id INTERACTION_MODAL_CREATE gave the form.

## `Interaction::components`

The form's components with what was entered, as Discord takes them.
A file upload's `values` are its files' places in `files`, as
`0` for the first.

## `Interaction::files`

The names of the files its file uploads carry, uploaded before
it's sent.

The names of the files it carries, to upload before it's sent.

## `Interaction::Command`

An app's command sent, as typed in the composer or chosen from a
message's or a person's menu.

## `Interaction::Autocomplete`

An app asked for its choices for the option being typed.

## `CommandUse`

An app command with the options entered, to run or to complete.

## `CommandUse::guild`

None in a DM or group DM.

## `CommandUse::application`

The command's application.

## `CommandUse::command`

The command as Discord's command index gives it, which the body
carries whole as `application_command`.

## `CommandUse::options`

The options as `/interactions` takes them: `{type, name, value}`
each, a subcommand or group as `{type: 1 or 2, name, options}`. A
file option's `value` is its index in `files`, a number. For an
autocomplete, the option being typed has `focused: true`.

## `CommandUse::target`

The message or user a context-menu command acts on.

## `CommandUse::files`

The names of the files the options carry, uploaded before it's sent.

## `Interaction::channel`

The channel it's used in, where its files are uploaded.

## `Interaction::again_when_limited`

Whether it goes again after a 429, as Discord's client sends a
command or a form again; a click or an autocomplete it drops.

## `Interaction::body`

The body of `POST /interactions` in the gateway session `session`,
with [`Self::files`] uploaded as `uploads`.

## `CommandUse::command_body`

The body of `POST /interactions` that runs the command (type 2), as
docs.discord.food's "Create Interaction" gives it, with its files
uploaded first as `uploads`, as Discord's client does.

## `CommandUse::autocomplete_body`

The body of `POST /interactions` that asks the app for its choices
for the focused option (type 4): the same data, without files. The
focused option's value is always a string, whatever its type, and
file options are left out.

## `attachments`

The uploaded files as `data.attachments` names them, each by its place,
`"0"` for the first, as an option's or a file upload's value names it.

## `typed_so_far`

Options as an autocomplete sends them: without files, and with the
focused one's value as a string.

## `Autocompletes`

Which autocomplete is the newest, whose answer alone is wanted, and when
the next may go: the first keystroke after a pause asks at once, and a
keystroke within [`AUTOCOMPLETE_PAUSE`] of another asks once typing stops
for that long, as Discord's client's debounce (leading and trailing).

## `Turns::quiet_until`

Until when keystrokes wait, pushed on by each.

## `Autocompletes::start`

Starts an autocomplete at `now`, which is the newest until the next
starts, and says whether it goes at once.

## `Autocompletes::due`

When one that waits may go, if it's still the newest by then.

## `Autocompletes::went`

One that waited went: the next keystroke asks at once again.

## `Autocompletes::newest`

Whether the autocomplete `start` gave `turn` is still the newest.

## `failure_reason`

What INTERACTION_FAILURE's `reason_code` means, in Discord's words.
