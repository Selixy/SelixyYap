# `open_channel.rs` (3)

## `OpenChannel::render`

A loaded message as the timeline shows it, with `id` for its row.
Previews it lacks go in `wanted`.

## `OpenChannel::links_changed`

The thread a message leads to, as SelixyYap knows it now if it does: its
name and count change after the message.
Whether a thread a shown message leads to changed apart from it: its
name, its count or whether it's archived, which its link shows.

## `Rendering`

What rendering a message depends on besides the message and its
previews: the names known, who this account is and blocks, the server's
roles and channels, which mentions show by name, and this account's roles
there and the mentions it suppresses, which decide which mention it.

## `Rendering::may_pin`

This account may pin messages here: anyone may in a DM.

## `Rendering::may_forward`

This account may forward messages from here: anyone may from a DM.

## `Rendering::deletes`

Whose messages this account may delete here.

## `Rendering::alike`

Whether messages render the same with either. A server's marks change
with its channels' unread state, which messages don't show.

## `upload_name`

The name a file goes to Discord under. Discord marks a spoiler by its name
starting `SPOILER_`, as its own client sends one.

## `change`

Applies an edit, a deletion or a reaction in `channel` to the messages
it changes; the snowflake of the one it changed, if any.
