# `gifs.rs`

GIFs as Discord's picker finds them, and the account's favourites.

Discord asks its GIF provider, Klipy now, through `/gifs/*`: trending
categories for the picker's home, a search, and terms to suggest when a
search finds little. Each GIF comes in the format asked for; SelixyYap asks for
`tinywebp`, as Discord's Linux client does, which its picture decoder
animates. Favourites live in the second settings protobuf,
`FrecencyUserSettings.favorite_gifs`, keyed by the GIF's page address.

## `MEDIA_FORMAT`

The format the picker asks for: small animated WebP.

## `LOCALE`

The language of category names and suggestions.

## `HOSTS`

Where GIFs' pictures come from, which Discord's client loads directly.

## `provider_media`

Whether `url` is a GIF provider's picture, which SelixyYap may download.

## `small_video`

Tenor's small MP4 of the GIF whose picture is `url`, which Tenor names
by the GIF's id and a code for the format: `AAAP1` the small MP4, 320px
wide, where `AAAAC` is the full GIF. Measured on Tenor's GIFs, it took
106 KB at the median, to the full GIF's few megabytes.

## `Gif`

A GIF the provider found.

## `Gif::id`

The provider's id, which `/gifs/select` reports a pick by.

## `Gif::url`

Its page, which a message sends and favourites are keyed by.

## `Gif::src`

Its picture in the format asked for.

## `Gif::gif_src`

The same as a `.gif`.

## `Category`

A trending search term, with a GIF of it for its tile.

## `Trending`

The picker's home: trending terms, and a GIF for its "Trending GIFs" tile.

## `https`

An address the provider gave without its scheme, `//media...`, with it.

## `Favorite`

A favourite GIF, as the settings keep it.

## `Favorite::url`

Its page, the key.

## `Favorite::src`

The picture shown for it.

## `Favorite::video`

The picture is a video rather than an image.

## `Favorite::order`

When it was added: one more than the newest before it.

## `FAVORITE_GIFS`

`FrecencyUserSettings.favorite_gifs`, a `FavoriteGIFs`: its `gifs`, a
map from page address to `FavoriteGIF`, and `hide_tooltip`.

## `KEY`

A map entry's key and value.

## `FORMAT`

`FavoriteGIF`'s fields; `format` is 1 for an image and 2 for a video.

## `read_favorites`

The favourites in base64 `FrecencyUserSettings`, as GET
`/users/@me/settings-proto/2` or USER_SETTINGS_PROTO_UPDATE carries them;
`None` when they don't say, as a partial update may not.

## `write_favorites`

The favourites as base64 `FrecencyUserSettings` holding only them, which
a PATCH of `/users/@me/settings-proto/2` puts in place of the old. The
tooltip that explains them hides once there are more than two, as
Discord's client hides it.
