# `message.rs` (3)

## `Shown::Poster`

Large, as the poster of the video embed at this index.

## `Shown::Sticker`

On its own, without a frame: a sticker.

## `Shown::Component`

In the component row with this slot: [`crate::components::Row::Media`]
or a section's thumbnail.

## `Reaction::key`

What SelixyYap shows: the emoji itself, or `:name:` for a custom one.

## `Reaction::emoji`

What Discord's API takes: the emoji itself, or `name:id`.

## `Message::mentions_me`

Whether it calls on this account, `me`, as Discord highlights it: by
name, through one of its roles in a server it has `marks` in, or
with @everyone or @here, unless its notification settings there
suppress those; or as a reply to its message. Its own messages never
do.

## `Message::names_me`

Whether it calls on `me` as Discord's client highlights it: by name,
a role or @everyone, as [`Self::mentions_me`] says. A reply that pings
puts the author it replies to in `mentions`, so it counts as a call
on them, as it does in Discord, which tints every reply that pings
you and none that doesn't.

## `Message::replies_to`

Whether it replies to a message of `me`'s, not being its own.

## `Message::timestamp`

Seconds since the Unix epoch, from the message's snowflake.

## `Message::reaction_forms`

What reacting with `key` means here: the key a chip shows it under,
the form the API takes, and whether it adds this account's reaction.
A reaction there answers to its key or its API form; a custom emoji
picked, as `name:id`, has the key the gateway will give it.

## `Message::react`

Adds or removes this account's or someone else's reaction. This
account's reaction counts once: adding it again, or removing it when
it isn't there, changes nothing, as clicks faster than the gateway
can bring such events.

## `Message::vote`

Adds or removes this account's or someone else's vote for `answer`.

## `snowflake_at`

The smallest snowflake at a time in Unix milliseconds.

## `iso_ms`

Unix milliseconds of an ISO 8601 time as Discord writes them, such as
`2026-10-06T14:05:00.123000+00:00`.

## `nonce`

A nonce like the official client's: a snowflake for the current time.

## `lasted`

How long a call lasted, as Discord says it.

## `written`

Whether a message of this kind was written, by a person or by an app
answering one's command, rather than a notice such as a join or a pin.

## `Notice`

What a notice in place of a message tells of, as Discord's client marks
it with an icon and links.

## `Notice::Pinned`

Its author pinned a message, by id, which the notice links to.

## `parse`

A message object, from the API or the gateway. Kinds SelixyYap doesn't show,
such as boosts, give `None`.

A forward's own content is empty: what it shows is the copy of the
original it carries.

## `interaction_quotes`

The message an app's answer to a message command, a button or a menu
quotes: the one it was used on, which a context menu command's answer
references, or the one with the button, unless that's the answer itself,
which the button updated.

## `invoker`

Who ran the command an app's message answers, when the app answered
as installed on their account alone, as Discord's client lets them
delete it.

## `poll_result`

The notice of a closed poll, from the fields of its embed, said after
its author's name as Discord's client says it: "'s poll … has closed."

## `votes_text`

"1 vote", "3 votes".

## `ids`

The ids `id` finds in a list.

## `spoils_links`

Whether a spoiler in `content` holds a link.

## `PREVIEW_WIDTH`

The size SelixyYap shows image previews at, at most: Discord's own cap for
an attached picture, scaled by its aspect ratio.

## `VIEW_WIDTH`

The image viewer's largest size.

## `alt_text`

Asks Discord's media proxy for the image fitted into `max_width` by
`max_height` and never enlarged, as the official client does, so a phone
photo doesn't download in full. It comes as WebP, but a GIF stays a GIF,
so it moves. With `animated`, as Discord's client asks, an animated
picture, such as an AVIF, comes as an animated WebP rather than its first
frame; a video's poster asks without, for its first frame alone.
Alt text Discord gave a picture or file, when it has any.

## `CustomEmoji`

A custom emoji a message shows: in its text as `<:name:id>`, or `<a:name:id>`
when animated, or as a reaction.

## `custom_emoji`

The custom emoji in a message's text, each once, in order.

## `picked_emoji`

An emoji picked to react with, `name:id` for a custom one, as the key
SelixyYap shows it under and the API's form.

## `emoji`

A reaction's emoji object as SelixyYap's key and the API's form.

## `author_name`

The name a message shows for its author: the server nickname it carries,
else the display name or username.

## `is_official`

Whether a user object is one of Discord's own accounts: the `system` user,
or one with the SYSTEM public flag (1 << 12).

## `Tag`

The server tag someone wears beside their name, as Discord's `primary_guild`
gives it: up to four characters from a server they chose to represent,
with that server's badge.

## `Tag::badge`

The address of the picture of the server's tag badge, when it has one.

## `Tag::guild`

The server it's from, by its id, which its card opens; none in a
profile saved before SelixyYap kept it.
