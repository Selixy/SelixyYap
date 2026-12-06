# `channels.rs`

The open channel and those open lately, and who is typing in them.

## `PreviewCache`

Decoded previews shared by all recent channels. Active rows hold their
own handles; closing a channel leaves only this bounded cache owning pixels.

## `Channels`

The open channel and those open lately, kept so going back to one shows
it at once. Closed channels follow live events too, and the latest page
loads again when one opens, for what they missed.

## `Channels::aside`

A thread shown beside the open channel, kept as live as it.

## `Channels::recent`

Newest last.

## `Channels::typing`

Who is typing in each channel, by user id, with their name and until when.

## `Channels::typed`

Where this account last told Discord it's typing, and when.

## `Channels::searches`

Counts member searches, so one typed over before it went is dropped.

## `SEARCH_PAUSE`

How long a member search waits for more typing before it goes to Discord.

## `Channels::typing_changed`

Forgets who stopped typing in `room`, or became blocked or ignored, and
says who still is, in the order they first started.

## `Channels::typed_by`

Notes that `user` is typing in `room`; someone already typing keeps their
place in the line.

## `Typist`

Someone typing in a room: who, the name shown, and until when.

## `Channels::close_aside`

Stops showing the thread beside the open channel.

## `Channels::keep`

Keeps a channel that closed among the recent ones.

## `Channels::follow`

Applies a live event to the closed channels. Each keeps only its
newest messages, as on closing; a busy one would otherwise grow for
the whole session.

## `Channels::missed`

Live events went by without them, so every channel loads its latest
page again when it next opens.

## `Channels::save`

Puts the newest messages of the channels that changed on disk.

## `Channels::shown_mut`

The open channel, or the thread beside it, if it's `room`.

## `Channels::is_open`

Whether `room` is on screen: the open channel or the thread beside it.

## `save`

Writes a channel's messages to disk, off the async threads.
