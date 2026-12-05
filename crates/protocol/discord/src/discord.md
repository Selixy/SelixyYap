# `discord.rs`

Discord servers, channels and DMs in SelixyYap's lists. They appear as servers,
channels and DMs with ids that can't collide with Matrix ones, so the
rail, channel list, DM list, timeline, voice dock and the one-call rule
cover them. A DM's id takes `@me` for its server, as in Discord's links.
The ids are known in every build; listing needs the `discord` feature.

## `KEPT_CHANNELS`

Discord channels kept after closing, so going back to one shows it at
once, and of each, the newest messages kept. Decoded previews use one
eight MiB cache across these channels and come back from disk after eviction.

## `set_custom_games`

The games this device names itself: an executable, by file name or full
path, and the game to show for it. Detection running takes them at once.

## `REQUESTS`

The categories message requests are listed under in the DM list.

## `MAX_PICTURE_BYTES`

Icons and avatars are small; anything larger isn't one.

## `BANNER_SIZE`

Profile banners, at the full profile's width; Discord's are 5:2.

## `PICTURE_SIZE`

The size Discord serves them at; a larger one is shrunk to it.

## `COLLECTIBLE_SIZE`

Decorations and nameplates. A decoration is 288 pixels square, shrunk to
show on the card's 96 pixels as sharply as an avatar on its 80. A nameplate,
448x84 or 672x126, is shrunk to the smaller, twice a row's height.

## `FRAME_SIZE`

A layer of a profile frame, about as wide as a card draws it past its
sides; a rail runs the card's height. Shrinking one twice as wide when
it's drawn leaves its edges jagged.

## `BADGE_SIZE`

The most a profile badge's icon is decoded at: twice the 20px it shows at.

## `EFFECT_SIZE`

The most a profile effect's picture is decoded at: Discord's are 450 by 880
pixels, and cover a card of 340 pixels or so.

## `PARALLEL_DOWNLOADS`

Pictures downloading at once. They have turns of their own, apart from
the previews' (see `Api::download`), so neither waits behind the other.

## `PARALLEL_DECODES`

Pictures decoding at once, from disk or the network.

## `PARALLEL_BUFFERS`

Encoded pictures held while downloading or decoding. Keeping room for
both preserves the eight network slots without reading an unbounded
number of cached pictures ahead of the four decoders.

## `PREFETCH_WORKERS`

Background cache-fill workers, shared across every prefetch call, enough
to use all network slots when no foreground picture is waiting.

## `PICTURE_TRIES`

Tries per picture whose download may work later, before its initial
shows for good.

## `FIRST_WAIT`

How long downloads wait after a failure, doubling with each one after.

## `read_kept`

A picture decoded from what was downloaded from `url`. When it's an
animation and SelixyYap keeps the file on disk, its frames read from there
rather than from a copy in memory.

## `FOLDER_PREFIX`

The start of a Discord folder's [`chat::ServerFolder::id`].

## `sender_user`

The Discord user a timeline message's sender names; none for Matrix.

## `parse_room`

The Discord server and channel of a channel's room id.

## `pub use selixyyap_discord::link::Route as DiscordRoute;`

A place in Discord named by one of Discord's own links.

## `discord_route`

The Discord route a link names, when SelixyYap can open it itself.

## `discord_link`

A link SelixyYap can open itself, written as one word, as
[`selixyyap_discord::link::parse_written`] writes it.

## `parse_server`

The Discord server a server id names, as [`server_id`] makes it.

## `parse_folder`

The folder id Discord's settings keep for a rail folder's id.

## `server_list_folders`

The rail's entries as Discord's settings keep them: a folder with its
servers' ids, a server outside any as an entry with no folder id. What
isn't a Discord server is left out.

## `status_parts`

A custom status or what someone is doing, as it shows: the address of the
picture of the custom emoji it starts with, and its words. See
`selixyyap_discord::member_list::activity`.

## `emoji_picture`

The address of a custom emoji's picture; none in a build without Discord.

## `voice_started`

When the session of a voice channel with people in it started; none
once it's empty, though Discord's word that it ended may lag.

## `in_voice`

Who is in a voice channel or DM call.

## `server_tag`

A server tag as SelixyYap's chat shows it.

## `presence`

Discord's presence as SelixyYap's chat names it.

## `index`

The servers, channels and DMs to list, in Discord's order: by category,
text channels before voice channels in each, and the latest DM first.
They stay listed while Discord reconnects; joining and sending wait for
the connection. Voice channels this account can see but not join are
listed locked, as in Discord, though their chat may be read, and
channels it can't send in are read-only. Channels hidden from it are
listed locked only with `show_hidden`.

## `Index`

[`index`], kept between snapshots: each server's rooms are made again
only when the server, this account's marks in it, who is in its voice
channels or its listed member count changed, so a large account's
thousands of channels aren't remade for every change. Rooms and servers
that come out the same as before are kept, so the application's lists go
on sharing them.

## `Index::dms`

The DMs, the latest first.

## `Index::dm_sources`

Each DM's room and what it was made from, by DM id.

## `Index::me`

Who the DMs were listed for: those a call rings leave this account out.

## `IndexedDm`

One DM's room, and what it was made from.

## `IndexedDm::source`

Compared by address: the tracker shares a DM between snapshots while
it doesn't change.
