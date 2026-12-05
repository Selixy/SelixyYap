# `bridges.rs`

Linking WhatsApp, Messenger, Instagram and LinkedIn, and showing what the
sidecar says of them. See docs/bridges.md.

## `Application::bridge_warn`

Shows the warning that comes before linking: these messengers don't
allow apps like SelixyYap.

## `Application::bridge_cancel`

Stops linking, or closes the warning.

## `Application::bridge_plugin_changed`

Loads a connected messenger's conversations again, one reload at a time.
A messenger's plugin was switched on or off: its program starts or stops.

## `Application::bridge_fetch`

The Download button of a file in a conversation this account never
wrote in: downloads it now, the one asked for.

## `Application::bridge_media_wanted`

The files to download of the open conversation's messages on screen,
and a few beyond: those a trusted conversation downloads by itself.
The sidecar's actor asks for each once, so asking again is harmless.

## `Application::bridge_directory`

What a bridged conversation just opened shows beside it: who is in a
group, or what the messenger says of the other person.

## `Application::bridge_person`

What the messenger said of the person beside a one-to-one
conversation goes into the card; a field it left out stays out.

## `Application::own_face`

The messages of a messenger's conversation with this account's own ones
under its Discord name and picture, until their messenger names them.

## `Application::bridge_trust`

The person's choice of whether a conversation's files download by themselves.
