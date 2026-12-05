# `commands.rs`

Commands for Discord, the work they started that finished, and live
events, carried out on the channels.

## `NOT_DISCORD`

Why a Discord command fails for a room that isn't Discord's.

## `command`

Carries out a command [`Command::route`] sends to Discord. Opening any
room closes the open Discord channel. Without Discord, the error says
why, and Discord commands fail with it.

## `aside`

Shows a thread beside the open channel, in place of any shown before,
or with none, stops.

## `direction`

Which history a command asks for, if any.

## `finished`

Applies background work that finished.

## `live`

Applies a gateway event to the open channel and those kept. Missed
events reload the open one; the others load again when next opened.

## `send_poll`

Forwards a Discord message to another Discord conversation, as Discord's
client does, then sends `note` there. Discord turns down a forward
between networks.
Posts a poll in a Discord conversation, as [`Event::PollPosted`] says.
