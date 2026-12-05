# `gifs.rs`

The GIF picker's commands: trending terms, searches, suggestions, the
account's favourites, and the pictures the picker shows.

## `MAX_GIF_BYTES`

The largest GIF picture the picker downloads. A favourite from another
client may be a full-size `.gif`.

## `command`

Carries out a GIF picker command, or gives back any other.

## `picture`

The GIF picture at `url`, fit to `width` by `height`.

## `favorite_picture`

A favourite GIF's picture, from the thumbnail kept of it, which this
makes the first time; its frames read from the file as they show.

## `MAX_FAVORITE_BYTES`

The most a favourite's picture downloads to make its thumbnail from:
Tenor's full-size GIFs took up to 24 MB.

## `KEPT_AS_IS`

A favourite's picture this small, or a video, is its own thumbnail. A
small GIF keeps its transparency, which VP9 can't.

## `KEPT_UNMADE`

A picture no thumbnail could be made of is kept if it's no larger, and a
start fetches a favourite's video ahead if it's no larger.

## `NoDownload`

Why [`download_gif`] has no file to give.

## `download_gif`

Downloads the GIF at `url` to a new file: Tenor's small MP4 when it's
Tenor's, up to `video_limit`, or else the picture itself, up to `limit`.
A host answering 429 isn't asked for the other.

## `make_thumbnail`

Makes the thumbnail of the favourite whose picture is at `url`, for tiles
`width` wide, from what [`download_gif`] downloads.

## `FETCHES_AHEAD`

How many favourites a start fetches ahead at once.

## `Ahead`

What one favourite's fetching ahead came to.

## `Ahead::Skipped`

An earlier start found it too large, or gone.

## `Ahead::Fetched`

Kept, at this many bytes.

## `Ahead::LeftForTile`

Larger than is cheap to keep: a tile makes its thumbnail.

## `FetchedAhead`

What a start's fetching ahead came to, which the log reports.

## `names_video`

Whether the address at `url` names a video, whose file is its own thumbnail
however large: most favourites' are Discord's proxy of one.

## `fetch_favorite_ahead`

Keeps the favourite whose picture is at `url` if that's cheap. A picture that
isn't a video gives up as soon as it passes [`KEPT_AS_IS`], for a tile to make
its thumbnail when it first shows, since encoding every favourite at a start
would cost far more than waiting. One too large or gone isn't asked for again
at a start.

## `is_own_thumbnail`

Whether the picture in `file`, `size` bytes, needs no thumbnail made of it.

## `keep_home_pictures`

Keeps the home's pictures at `urls`, each trending term's first GIF, so its
tiles animate from the disk, and lets go of those it no longer offers.

## `kept_home`

The home Discord last answered, as the picker shows it.

## `kept_gif`

One of the home's GIFs as it is kept.

## `now_ms`

The time now, in Unix milliseconds.

## `keep_home_picture`

Keeps the home's picture at `url` in the home's own cache, unless it's there
already.

## `thumbnail`

Keeps the picture downloaded to `download` as the favourite's thumbnail:
itself when it's a video or small, and otherwise a VP9 WebM of it at
`width`, a tenth of a WebP's size.

## `favorite_gif`

A message's picture as a GIF to keep among the favourites, as Discord's
client offers it on any picture that moves: by the address it was linked
by, a GIF's page or the picture's own, or an attached file's address.

## `favorite_key`

`url` as Discord's client keys a favourite by: an attached file's address
on Discord's CDN or media proxy without `ex`, `is` and `hm`, which sign it
for a while, and any other address as it is.

## `discord_host`

Whether `host` is `known` as Discord's client matches it: itself, a name
under it, or a numbered sibling such as `cdn-2.discordapp.com`.

## `favorites`

The favourites another client changed, as SelixyYap shows them.

## `tests::noisy_gif`

A GIF of noise, which compresses badly, so `frames` frames make a
large file.
