# `cache.rs` (3)

## `picture_file`

Where the picture at `url` is kept, if it's one SelixyYap keeps: plain
when it's public on Discord's CDN, else encrypted. The media proxy signs
its addresses for a while; the signature isn't part of the key, so a
picture signed again is found.

## `picture_is_kept`

Whether the picture at `url` is kept on disk, without reading it: what a
prefetch checks before asking for one again.

## `KeptPicture`

A picture kept on disk: plain, or encrypted.

## `KeptPicture::length`

How long the picture is, without its encryption.

## `KeptPicture::open`

The picture, read as it's needed, from wherever it seeks.

## `KeptPicture::read`

The whole picture.

## `KeptPicture::write`

Keeps `data` as the picture. Without a key, an encrypted one isn't.

## `KeptReader`

A kept picture as it's read.

## `KeptReader::length`

How long the picture is, without its encryption.

## `unsigned`

`url` without the media proxy's signature: its `ex`, `is` and `hm`.

## `picture`

The picture at `url`, if it was kept.

## `kept_picture`

The picture at `url` as it's kept, if it is.

## `keep_picture`

Keeps the picture downloaded from `url`, if it's one SelixyYap keeps, and
gives it back; none only when keeping it panicked.

## `prune`

Deletes the least lately used files until those left take under three
quarters of `size` and number under three quarters of `count`, once
they pass either.

## `forget`

Deletes everything kept, as when unlinking.

## `save`

Writes the account to `file` as it goes, rather than all at once: as
JSON in memory, with a copy of the names, saving took 7-11 MiB every 20 s
on an account of 3,000 people.

## `write_bytes`

Writes beside `file`, readable only by this user, then swaps it in, so
it's never seen half written.

## `write_with`

Writes what `fill` puts in the writer as [`write_bytes`] does.

## `open_in_folder`

Opens `file` with `options`, making its folder first if it's gone: one
made at the start, or the whole data folder, can be deleted while SelixyYap
runs, by a cleaner, and every save after would fail.

## `tests::keeps_the_account_messages_and_pictures_for_their_login`

With what's this account's there, in the server's own object.
