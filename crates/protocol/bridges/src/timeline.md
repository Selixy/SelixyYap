# `timeline.rs`

The open conversation's loaded messages, oldest first. Nothing is kept for
any other conversation, and no message of this one goes to disk.

## `PAGE`

How many messages a page of history asks for.

## `Timeline::oldest`

The sidecar's id of the oldest message loaded, which the next page
of history goes before.

## `Timeline::attachment`

The attachment `index` of the message `item`, as the sidecar named it.

## `Timeline::refresh`

Shows every message again, after what they are shown with changed.

## `Timeline::settle`

Ticks stay on two of this account's messages: the newest one read, and
the newest one sent that isn't read yet, if it's after it.

## `Timeline::prepend`

A page of history, the newest first as the sidecar sends it, goes
before what's loaded.

## `Timeline::prepend_more`

A batch the sidecar fetched from the phone after the page ran short,
the newest first: what isn't loaded yet goes before what is, and the
start is reached only when the phone has nothing older.

## `Timeline::upsert`

A live message, or one already loaded that changed.

## `Timeline::toggle_reaction`

This account's reaction `key` to message `id` added, or taken back if
it is there; whether the message is loaded.

## `Timeline::remove`

Whether it was there.

## `quoting`

The message an answer quotes, when it is among those loaded.
