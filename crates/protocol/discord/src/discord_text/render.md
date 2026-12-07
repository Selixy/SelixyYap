# `render.rs`

Discord's messages, profiles, embeds and members as SelixyYap's chat shows
them.

## `notification`

A new Discord message as a notification: who wrote it, by their name in the server,
and what it says, or what it carries when it has no text.

## `found`

A message as a pinned message or a search result shows it: who wrote
it, by their name, avatar and role colour in `server`, or for a DM with
none, their own; when; and what it says, and the files it carries.
[`with_previews`] brings its pictures.

## `used_command`

The line above an app's answer: who used which command, in `guild`'s
names and `server`'s colours, unless it quotes a message instead, as
one to a message's command or a button does.

## `chat_voice`

A Discord voice message's recording, as its card shows it.

## `chat_notice`

A Discord message's notice, as the timeline marks it.

## `system_body`

What a notice, such as a pin or a call, says: its author's name, then
what they did. A closed poll's says "Ann's poll".

## `chat_poll`

A Discord poll as a message shows it; `own` is this account's, which
may end it.

## `with_previews`

Gives `found`, as [`found`] made them from `messages`, the previews of
their first [`selixyyap_model::chat::FOUND_PICTURES`] pictures each, as the timeline shows
them: from the previews the recent channels share, or downloaded a few
at a time. One that can't be had is marked so.

## `preview`

A picture downloaded and decoded at the timeline's preview size.

## `decode`

A picture downloaded from `url`, decoded to fit `width` by `height`: as
Lottie when `url` is a Lottie sticker's, which nothing else is.

## `found_in`

Messages found in a room, as [`found`] shows them, with the room's server.

## `hits_in`

Messages a search found in a server, or with [`selixyyap_discord::ready::PRIVATE`]
in DMs, as [`found`] shows them, each with its room.

## `custom_emoji`

The custom emoji a message draws: its text, cards, embeds (title,
description, field names and values), reactions and poll answers.

## `emoji_in`

The custom emoji in Discord's markup.

## `send_topic`

Sends the open server channel's topic, as [`Event::Topic`], when it
opens (`opened`), and after that when the topic changes, or the names
of people it mentions do.

## `topic`

A channel's topic, from Discord's markup, as SelixyYap shows it.

## `forum_topic`

A forum's topic, its post guidelines, by server and channel id.

## `rendered`

A message's body as SelixyYap shows it, and who and what it mentions there.

## `mention_groups`

The roles a message in a server channel may mention, after @everyone and @here
for those allowed them, then the channels it may link with `#`.

## `chat_badges`

A Discord profile as SelixyYap's profile card shows it, with the server's role
names, colours and names known now.
A profile's badges, as the card shows them.

## `button_emoji`

The emoji of a row's buttons and menu options, in Discord's markup.

## `chat_card`

A message's components as SelixyYap shows them, their mentions written as
names.

## `sent_id`

The Discord message id of a sent message's timeline item.

## `tests::an_animated_emoji_is_asked_for_as_an_animated_webp`

An animated emoji is asked for as `.webp?animated=true` and a still one
as a PNG. Discord's CDN answers 415 to `.gif` for an emoji that was not
uploaded as a GIF; the picture then fails for good and a message made of
that emoji alone looks empty.
