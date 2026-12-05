# `chat.rs`

The desktop owns presentation; this task owns the networks and voice.
Discord and the bridged messengers are Cargo features, so a build carries either or both.
Each network runs in its own module beside this one: `discord_text` for
Discord and `bridges` for the other messengers. This module routes the UI's
commands to them.

## `Route`

Who carries out a command.

## `Route::Bridge`

The messengers a sidecar carries; see [`crate::bridges`].

## `Route::Every`

Every network, each for its own rooms.

## `Command::route`

Which network a command is for: the one whose room or account it
names, or every network when it changes which room is open.

## `can_restore`

Whether SelixyYap can start without the sign-in screen: with the Discord
account linked on this device, or always in a build without Discord.

## `Wake`

What woke the actor. Each network's own events are handled by its module.

## `discord_failed`

Logs why Discord couldn't start, and says so as the person sees it.

## `unlink_discord`

Forgets the linked Discord account on this device: leaves its call, ends
its session on Discord, and stops it.

## `tests::gif`

An animated GIF of `count` frames of one colour each, 50 ms apiece.
