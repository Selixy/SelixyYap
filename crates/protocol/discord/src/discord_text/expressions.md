# `expressions.rs`

Emoji and Stickers in a Discord server's settings: listing them,
uploading, renaming and deleting them as Discord's client does, and
reading a picture chosen for a new one. See "Emoji" and "Stickers" in
docs/discord/server-settings.md.

## `EMOJI`

An emoji as Discord's client sends one: square, at most 128 pixels, and
under 256 KB; its preview at the size the upload dialog shows it.

## `STICKER`

A sticker: within 320 pixels and under 512 KB, with a preview at the
size Discord's upload dialog shows it.

## `STICKER_FILE`

The largest file SelixyYap reads for a sticker before it shrinks it.

## `TOO_MANY_EMOJI`

Discord's codes for a server out of emoji slots, static or animated, and
for a picture too big.

## `command`

Acts on Emoji or Stickers, or gives back any other command.

## `server_preview`

How many of a server's members are around, and whether Discover lists it,
for the card of one of its emoji.

## `tag_server`

What a server tag's card shows of the server it's from.

## `emojis`

A server's emoji, as Emoji lists them.

## `server_sticker`

Lottie stickers draw only in messages.

## `uploader`

Who uploaded an emoji or sticker: their name, and their username under
it when it differs.

## `read_emoji`

The picture at `path` as a new emoji: its middle, square, at most 128
pixels; a GIF goes as it is, so it stays animated.

## `read_sticker`

The file at `path` as a new sticker, as Discord's client prepares one:
a GIF or an animated PNG goes as it is; a JPEG, or a PNG over 512 KB,
becomes a PNG within 320 pixels, keeping its shape. Over 512 KB after
that, it's refused.

## `animated_png`

Whether a PNG is animated: an `acTL` chunk before its first `IDAT`, as
Discord's client checks.
