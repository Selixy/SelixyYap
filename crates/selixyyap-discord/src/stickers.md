# `stickers.rs`

The picker's stickers: a server's own and Discord's default packs, as
Discord lists them and as the picker sends them.

## `TILE_SIZE`

The size the picker's tiles show a sticker at, which is a sticker's own
size as Discord draws it there.

## `MESSAGE_SIZE`

The size Discord shows a sticker at in a message.

## `Sticker`

A sticker the picker offers.

## `Sticker::format`

Discord's `format_type`: 1 PNG, 2 APNG, 3 Lottie, 4 GIF. A missing
one is a PNG.

## `Sticker::unavailable`

A server's sticker its boosts no longer cover, `available: false`:
Discord's client leaves it out of the picker.

## `Sticker::picture`

Its picture's address, at the size the picker's tiles show it.

## `Collection`

Stickers the picker lists under one heading: a server's own, or one of
Discord's default packs.

## `Collection::id`

The pack's id, or a server's for its own stickers.

## `parse`

One sticker, as a sticker pack lists it.

## `parse_all`

A list of stickers, as a guild object's or GUILD_STICKERS_UPDATE's
`stickers`.

## `packs`

Discord's default packs, as `GET /sticker-packs` answers them, in its
order; a pack with no sticker is left out.
