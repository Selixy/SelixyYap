# `chat.rs` (13)

## `Command::Typing`

This account is typing in a room, or stopped. Backends tell others no more
often than their network expects.

## `Command::MarkRead`

Mark a room read up to its newest message. Discord marks it read in
SelixyYap, and on Discord with `sync`.

## `Command::SaveDraft`

Store a room's composer text in the encrypted session store; empty text clears it.

## `Command::Earlier`

Load the page of history before the room's oldest loaded message;
[`Event::HistoryLoaded`] follows. A backend loads one page at a time
per room, and answers at once when the first message is loaded.

## `Command::Later`

Load the page after the newest message of a window of older
messages, which [`Command::Around`] opened; [`Event::HistoryLoaded`]
follows, and says when the window reached the newest message.

## `Command::Around`

Show the messages around an item of the open room in place of its
timeline: a window of older messages, unless it reaches the newest.
[`Event::HistoryLoaded`] answers first; the timeline follows, the
window or, when loading it failed, what was shown. Any page of
history on its way is dropped.

## `Command::Present`

Show the room's newest messages again in place of a window of older
ones, reusing those the backend kept where it can.

## `Command::VisibleMessages`

The timeline items in or near the viewport. Only their image previews
need decoding; metadata for other loaded items stays available. While
the timeline follows its newest message, `at_end`, a busy one lets go
of its oldest; rows above go without moving it only then.

## `Gif`

A GIF Discord's picker found.

## `Gif::id`

The provider's id, which a pick is reported by.

## `Gif::url`

Its page, which a message sends and favourites are kept by.

## `Gif::src`

Its picture.

## `Gif::gif_src`

The same picture as a `.gif`.

## `GifCategory`

A trending search term in the GIF picker, with a GIF of it.

## `Sticker`

A sticker the sticker picker offers.

## `Sticker::format`

Discord's `format_type`: 1 PNG, 2 APNG, 3 Lottie, 4 GIF.

## `Sticker::picture`

Its picture's address, at the size the picker's tiles show it.

## `Sticker::usable`

This account may use it where it is looking: another server's sticker
or Discord's own needs Nitro, which the picker marks with a lock.

## `StickerCollection`

Stickers the picker lists under one heading: a server's own, or one of
Discord's default packs.

## `StickerCollection::id`

The pack's id, or a server's for its own stickers.

## `PlaceUses`

How often a Discord server or channel was used: in all, and when lately,
in Unix milliseconds, oldest first.

## `DiscordEmojis`

The Discord account's favourite emoji and the emoji it uses, as all its
clients share them: each a custom emoji's id or a Unicode emoji's Discord
name, such as `skull_crossbones`; `None` for one not known, or in an update,
not changed.

## `DiscordEmojis::favorites`

In the order the account favourited them.

## `DiscordEmojis::reactions`

Those it reacts with, which its clients count apart.

## `FavoriteGif`

A favourite GIF, as Discord's settings keep it.

## `FavoriteGif::url`

Its page, by which it's kept.

## `FavoriteGif::src`

The picture shown for it.

## `FavoriteGif::video`

The picture is a video rather than an image.

## `FavoriteGif::order`

When it was added: one more than the newest before it.

## `FavoriteGif::of`

`gif` as a favourite after those `kept`, as Discord's client adds
one: a video keeps its `.gif` instead, which every client shows.

## `InvitePreview`

What an invite to a Discord server shows before joining by it.

## `InvitePreview::server`

The server, by its server id, its name and the address of its icon.

## `InvitePreview::room`

The channel joining lands in, by its room id, its name, Discord's
type of it, which joining names, and whether it's a voice channel.

## `InvitePreview::members`

How many members the server has, and how many are online, when
Discord counts them.

## `ServerPreview`

What the card of a Discord server's emoji shows of it beyond the name and
icon SelixyYap already has, as `GET /guilds/{guild.id}/preview` answers.

## `ServerPreview::online`

How many of its members are online, when Discord counts them.

## `ServerPreview::discoverable`

Discover lists it, as the features it lists say.

## `TagServer`

What a server tag's card shows of the server it's from, as `GET
/guilds/{guild.id}/profile` answers.

## `TagServer::icon`

The address of its icon, when it has one.

## `TagServer::description`

What it says of itself; empty without it.

## `TagServer::members`

How many members it has, and how many are online, when Discord
counts them.

## `TagServer::created_ms`

When it was made, from its id, in Unix milliseconds.
