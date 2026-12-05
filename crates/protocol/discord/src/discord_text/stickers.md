# `stickers.rs`

The sticker picker's commands: Discord's default packs, the pictures the
picker shows, and a sticker clicked.

## `MAX_STICKER_BYTES`

The largest sticker picture the picker downloads: a sticker is a PNG,
APNG or GIF under 512 KiB, or a Lottie animation of JSON under 2 MiB.

## `command`

Carries out a sticker picker command, or gives back any other.

## `sticker`

A sticker as the picker sends and names it.

## `collection`

A pack as the picker lists it.

## `sticker_picture`

The sticker picture at `url`, at the size the picker's tiles show it: a
Lottie sticker drawn as it animates, and any other as a picture. The
download finds it kept on disk when the start fetched it ahead.

Only a Lottie sticker's address reaches ThorVG's parser.
