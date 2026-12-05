# `silent.rs`

Stand-ins for the speakers and the microphone while [`super::silence_audio`]
holds: what's written is dropped and what's read is silence, each at the
pace a device would take or give it, so code waiting on a stream waits as
long as it would. Tests run on them, so a test is never heard and never
hears the room.

## `length`

How long `bytes` of `format` play.

## `Output`

Speakers that play nothing.

## `Output::queue`

How much may wait to play before a write waits.

## `Output::played`

When what's been written so far has played.

## `Input`

A microphone that hears nothing.

## `Input::heard`

When the next read's samples have been heard.
