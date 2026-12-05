# `stickers.rs`

The sticker picker, as Discord's client has it beside the GIFs and the
emoji: every server's stickers, Discord's default packs, and the account's
favorites and most sent. A click sends the sticker as a message of its own.

Every server's stickers show, as the emoji picker shows every server's
emoji: the open server's list first, since they're usable there without
Nitro, and the rest greyed with a lock until Nitro. Discord's default packs
are anyone's to send, as its client has them. A server's stickers come with
the snapshot, as READY and GUILD_STICKERS_UPDATE give them, and one its
boosts no longer cover isn't listed. The default packs are kept on disk for
a day and the pictures are fetched ahead into the disk cache; the pictures
decoded for the tiles, and the lists, are held only while the picker is
open.

## `StickerPicture`

A picture the picker shows, by its address.

## `StickerUse`

A sticker this device sent, and how often, which Frequently Used lists.

## `FREQUENT_STICKERS`

How many stickers Frequently Used offers, as Discord's client does.

## `ServerStickers`

A server's own stickers, by its id.

## `StickerPicker::server_for`

The open room's server: its stickers are usable without Nitro and list
first. A DM has none.

## `StickerPicker::external`

The open room lets this account send another server's stickers, with
Nitro: a DM does, and a server's channel with Use External Stickers.

## `StickerPicker::servers`

Every server's own stickers that came, as the snapshot or Discord gave
them.

## `StickerPicker::query`

What the search field says: the stickers whose names hold it list.

## `StickerPicker::uses`

The stickers this device sent, the most used first: Frequently Used.

## `StickerPicker::favorites`

The stickers this device keeps, which Favorites lists first.

## `StickerPicker::packs`

Discord's default packs: those kept on disk until its answer comes.

## `StickerPicker::loading`

Discord is being asked for the packs.

## `StickerPicker::error`

Why the packs couldn't be fetched.

## `StickerPicker::pictures`

The pictures of the tiles shown, and how to show them.

## `StickerPicker::prefetched`

The packs and favourites whose pictures were fetched ahead, by id.

## `StickerPicker::prefetched_servers`

Each server's list of stickers whose pictures were fetched ahead, by
its id: the snapshot shares a list until it changes.

## `StickerPicker::asked`

Discord was asked for the packs, so a snapshot doesn't ask again;
opening the picker does, which retries what failed.

## `ListedCollection`

A collection the picker lists, its stickers borrowed: what the grid lays
out from, so a refresh with nothing new copies no sticker.

## `ListedCollection::stickers`

Each sticker it lists, and whether this account may use it where the
picker is looking.

## `ListedCollection::of`

The collection, or none when the search leaves it no sticker.

## `StickerPicker::collections`

The collections the picker lists: Favorites, Frequently Used, then
every server's own stickers — the open server's first — and Discord's
default packs. A search keeps the stickers whose names hold it. A
sticker this account may not use where it is looking is `usable`
false, which the picker shows greyed with a lock.

## `StickerPicker::listed`

The same collections, their stickers borrowed: what the picker's grid
lays out from, so a scroll or a refresh that brings nothing new copies
no sticker.

## `StickerPicker::frequent_stickers`

The stickers Frequently Used lists: those this device sent, the most
sent first, and Discord's first ones until one is.

## `AppState::can_pick_stickers`

The sticker picker is offered: in a Discord room this account can
write in, as the GIFs are.

## `Application::close_stickers`

Closes the picker, letting go of the pictures it decoded and the
lists it made of the snapshot's, which its next opening makes again.

## `Application::follow_sticker_server`

Takes the open room's server, and the stickers the snapshot carries of
every server, while the picker is open.

## `Application::snapshot_stickers`

Every server this account is in, its name and the stickers the
snapshot gave it that its boosts cover, by id.

## `Application::server_name`

The name of the server `id`, as the snapshot has it.

## `Application::load_sticker_packs`

Asks Discord for its default sticker packs, unless SelixyYap has them
for this session or is asking already.

## `Application::sticker_packs_came`

The default packs as Discord answered them.

## `Application::kept_sticker_packs_came`

The default packs as SelixyYap kept them, shown until Discord's come.

## `Application::follow_picker_stickers`

Takes the server's stickers as a change gave them, when the picker
lists that server.

## `Application::prefetch_stickers`

Fetches the pictures of every sticker the picker offers into the disk
cache, ahead of it showing them, once a collection: nothing is decoded
or held, and a tile then reads its picture from the disk.

## `Application::stickers_shown`

The pictures of the picker's tiles in sight: those are asked for and
the rest let go, so a tile scrolled away or a closed picker costs no
memory.

## `Application::sticker_picture_came`

A sticker's picture came, or failed to.

## `Application::pick_sticker`

A sticker clicked: sends it as a message of its own in the open room,
and the picker closes. One this account may not use goes nothing, as
the picker shows it locked.

## `Application::search_stickers`

The search field changed.

## `Application::favorite_sticker`

A sticker's star: keeps it among the favorites, or lets it go.

## `Application::sticker_sent`

A sticker was sent, or why it couldn't be.
