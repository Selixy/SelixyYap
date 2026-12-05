# `cache.rs` (2)

## `gif_file`

Where the thumbnail of the favourite GIF whose picture is at `url` is
kept, and where its picture downloads to first.

## `kept_gif`

The thumbnail kept of the favourite GIF whose picture is at `url`.

## `has_gif`

Whether a thumbnail is kept of the favourite GIF whose picture is at `url`,
without counting as showing it.

## `skip_gif_ahead`

Remembers that a start shouldn't ask for the favourite GIF at `url` again,
being too large to fetch ahead or gone: asking at every start would cost a
request each. A tile still asks when it shows.

## `gif_ahead_skipped`

Whether [`skip_gif_ahead`] remembers the favourite GIF at `url`.

## `gif_room`

How many more bytes a start may fetch ahead into `discord-gifs/`.

## `for_each_file`

Runs `each` on the files in `directory`.

## `kept_gif_home`

The home's picture kept for the GIF at `url`, which a tile reads.

## `keep_gif_home`

Keeps the home's picture at `url`, downloaded to `from`, as it came, for
its tile to animate from.

## `retain_gif_home`

Keeps the home's pictures of exactly the GIFs at `urls`: the home is what it
shows now, so a picture it no longer offers goes.

## `retain_gif_thumbnails`

Keeps thumbnails of no GIFs but the favourites at `urls`: one of a GIF
nobody favourites any more goes, whatever room is left.

## `retain_gifs_in`

Deletes the pictures in `directory` of GIFs other than those at `urls`,
though not a download, which may be in progress.

## `gif_download`

A new file to download the picture at `url` into, before it becomes the
favourite's thumbnail or makes one. It's this download's alone: two of one
GIF at once don't write over each other.

## `keep_gif`

Keeps `thumbnail` as the favourite's at `url`: a file to move there, as a
download from [`gif_download`] is, or bytes to write.

## `KeptGif`

A favourite GIF's thumbnail to keep.

## `STICKER_PACKS_FRESH`

How long Discord's default sticker packs, as it last answered them, are
shown before it is asked again: they change when it ships new ones.

## `KeptStickerPacks`

Discord's default sticker packs as the picker last had them, with when
they came.

## `KeptStickerPacks::fetched`

When Discord's answer came, in Unix milliseconds.

## `sticker_packs`

Discord's default sticker packs as the picker last had them. It reads the
disk, so the async side calls it off its threads.

## `read_packs`

[`sticker_packs`] from `file`, which a test can give it.

## `keep_sticker_packs`

Keeps Discord's default sticker packs as they just came, stamped with the
time, so a start shows them without asking.

## `write_packs`

[`keep_sticker_packs`] into `file`, which a test can give it.

## `sticker_packs_are_fresh`

Whether the packs that came at `fetched` are still worth showing as they
are, without asking Discord again.

## `now`

This moment, in Unix milliseconds.

## `videos`

Where a video downloads while it plays, on disk rather than in memory,
as the temporary directory may be. The file goes when playing stops.

## `load`

What was saved for this login, to show while connecting. From now on
the files are this login's, encrypted with `key`; without one, nothing is
read or kept.

## `relogin`

Discord refreshed the login to `token`: the files the one before kept
are this one's from now on. Only the login's hash at the start of each
is written, in place, since the new one is as long. It writes to disk,
so the async side calls it off its threads.

## `read_sealed`

What `file` holds for this login, as it reads: none when it's missing,
another login's, or doesn't read with this key.

## `open_sealed`

Opens `file`, encrypted for this login. Another login's, or any without
a key, is denied.

## `write_sealed`

Writes `value` to `file` for this login, encrypted, as it goes. Without
a key it isn't kept.

## `write_sealed_with`

Writes what `fill` puts in the writer to `file` as [`write_sealed`] does.

## `keep_lists`

The member lists to save with the account from now on.

## `keep`

Saves the account while connected, a while after it changes, until the
service ends.

## `channel_file`

Where a channel's messages are kept. Channel ids are numbers, which keeps
the name a plain file name.

## `messages`

The messages kept of a channel for this login, oldest first.

## `merge_messages`

Adds `incoming` to a channel's saved messages, a message in both taking
the incoming copy, and keeps the newest [`CHANNEL_MESSAGES`]. It writes to
disk, so the async side calls it off its threads.

## `save_messages`

Keeps a channel's newest [`CHANNEL_MESSAGES`] messages, oldest first. It
writes to disk, so the async side calls it off its threads.

## `profile_file`

Where a user's profile in a server is kept, or with [`PRIVATE`] outside
any. Ids are numbers, which keeps the name a plain file name.

[`PRIVATE`]: crate::ready::PRIVATE

## `profile`

The profile kept of a user in a server, or outside any, for this login.
It reads the disk, so the async side calls it off its threads.

## `save_profile`

Keeps a user's profile as [`profile`] reads it. It writes to disk, so the
async side calls it off its threads.
