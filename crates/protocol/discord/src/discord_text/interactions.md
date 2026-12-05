# `interactions.rs`

Bots' buttons, select menus and forms used as this account, apps'
commands run and autocompleted, and the gateway's word on each, by its
nonce. See docs/discord/messages.md, "Bots' buttons, menus and forms" and
"Sending apps' commands". Each interaction comes from a click, a submit,
a command sent or a keystroke; none is sent again on its own.

## `FAILED`

What a message says under the control that failed, as Discord's client.

## `TOO_FAST`

Discord's client says this when a control is clicked faster than
Discord takes.

## `refused`

Why an interaction Discord didn't take failed, as Discord's client says
it: a refusal in its words, anything else in SelixyYap's.

## `command`

Carries out an interaction command, or gives back any other.

## `interact`

Sends `interaction`, with the files a form carries read in, then says if
Discord refused it, or if the gateway never answered it. The answer
itself comes as a live event; see [`live`].

## `run_command`

Runs an app's command: reads its files, sends them with it in one
request, then says, as [`interact`] does, if Discord refused it or never
answered.

## `autocomplete`

Asks an app for its choices for the option being typed, and passes them
on if this is still the newest autocomplete when they come. A failed one
gives nothing: the choices already shown stay.

## `command_use`

A command to send, with the paths of its files, or why it can't go.

## `MAX_COMMAND_FILES`

The most files one interaction carries, as docs.discord.food gives it.

## `live`

Turns the gateway's word on an interaction, or on app commands, into its
event, or gives back any other live event.
