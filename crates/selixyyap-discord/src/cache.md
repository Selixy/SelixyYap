# `cache.rs`

Discord as SelixyYap last saw it, on disk, so the next start shows it at once
while SelixyYap connects, and Discord's answers replace it as they come.

- `discord-account.json`: who the account is, its servers and their
  channels, its DMs, friends and status; the names SelixyYap learned, which
  messages and member lists show people by; and the member lists shown
  lately. Calls and who is in voice are left out, since they're over by
  then. Written at most every [`SAVE_DELAY`] while connected.
- `discord-messages/`: each channel shown lately, its newest
  [`CHANNEL_MESSAGES`] messages, for the [`CHANNELS`] used last.
- `discord-profiles/`: each profile shown lately, outside servers or in
  one, as Discord last gave it, for the [`PROFILES`] shown last. A card
  shows it at once while Discord's answer comes.
- `discord-pictures/`: avatars, banners, server icons, emoji and
  stickers. Discord gives each version of a picture its own address, so
  a kept one never goes stale. The least lately shown go past
  [`PICTURES_SIZE`].
- `discord-previews/`: the media proxy's previews of attachments and
  links. The least lately shown go past [`PREVIEWS_SIZE`].
- `discord-videos/`: the video playing, while it does; see [`videos`].
- `discord-build-number`: the web client's build number as its page last
  gave it, so a start connects with it at once; see
  [`crate::api::Api::learn_build_number`].
- `discord-favorite-gifs.json`: the favourite GIFs, as Discord's settings
  last gave them, so the picker shows them before Discord answers.
- `discord-gifs/`: a thumbnail of each favourite GIF, by its picture's
  address, for as long as the GIF is favourited: see
  [`retain_gif_thumbnails`]. The least lately shown go past [`GIFS_SIZE`].
- `discord-gif-home/`: the home's pictures, each trending term's first GIF,
  fetched ahead so the home shows at once; see [`retain_gif_home`].
- `discord-gif-home.json`: the home as Discord last answered it, with when,
  so a start within [`GIF_HOME_FRESH`] shows it without asking Discord. It
  is public — nobody's data — so it is not sealed.
- `discord-server-stickers.json`: each server's own stickers, by its id, as
  the picker last had them, so it lists them at once next time.
- `discord-sticker-packs.json`: Discord's default sticker packs, as the
  picker last had them and when, so it shows them at once and fetches
  their pictures ahead of opening. Public — every account has the same
  ones — so it is not sealed.

The files name the login they belong to by a hash of the token, so another
account linked meanwhile starts empty, and unlinking deletes them all.
They're readable only by the user. The account, messages, profiles,
favourite GIFs and previews are encrypted, with a key kept beside the
token in the OS credential store (see [`sealed`]), so a backup or a disk
read without it shows none of them. The pictures, public on Discord's
CDN, aren't, nor the video playing, gone once it stops.

## `SAVE_DELAY`

Changes within this long go to disk together.

## `PICTURE_PATHS`

Where on Discord's CDN the pictures SelixyYap keeps live.

## `PICTURES_SIZE`

The most the kept pictures take; the least lately shown go first.

## `PREVIEWS_SIZE`

The most the kept previews take; the least lately shown go first.

## `GIFS_SIZE`

The most the favourite GIFs' thumbnails take; the least lately shown go
first. A start fetches ahead no further than [`prune`] brings them down to,
so it doesn't fetch again what pruning just let go.

## `LARGEST_PICTURE`

Downloads larger than this aren't kept, such as a file being saved.

## `CHANNELS`

The most channels whose messages are kept; the least lately used go.

## `CHANNEL_MESSAGES`

Of each channel, the newest messages kept.

## `PROFILES`

The most profiles kept; the least lately shown go. One takes 1-5 KB.

## `LOGIN`

The login whose files are read and written: a hash of its token.

## `KEY`

The key they're encrypted with, while the credential store gives one.

## `LISTS`

The member lists to save with the account, as the service last kept them.

## `Saving`

[`Saved`] as it's written, from what the service holds rather than
copies of it.

## `LockedNames`

The names, read only while they're written, so learning names waits
for them alone rather than the whole account.

## `Loaded`

What the account file held for this login.

## `keep_in`

Keeps the account in `file` from now on, and the rest beside it. A
session already running keeps saving where it started, so switching to
another account never writes the one before into the new folder.

Downloads SelixyYap didn't finish before it last closed.

Videos played before SelixyYap last closed.

## `unsealed`

Deletes `files`, and those in `directories`, that SelixyYap kept before it
encrypted them.

Not one being written, which ends in `.partial`.

## `games_file`

Public, account-independent game catalogue, stored beside the account cache.

## `build_number`

The web client's build number as its page last gave it, public and the
same for every account, kept beside the account cache. It reads the
disk, so the async side calls it off its threads.

## `keep_build_number`

Keeps the build number for [`build_number`].

## `favorite_gifs`

The favourite GIFs kept for this login. It reads the disk, so the async
side calls it off its threads.

## `pictures_kept`

How many pictures this login has kept, for telling a start that has never
shown one from one whose cache was filled before.

## `kept_in`

The files `folder` holds, which is none that isn't there.

## `keep_favorite_gifs`

Keeps the favourite GIFs for this login, as [`favorite_gifs`] reads them.

## `GIF_HOME_FRESH`

How long the home Discord answered is shown before it is asked for again:
its terms are trending ones, which move daily.

## `KeptHome`

The GIF picker's home as Discord last answered it: its terms with their first
GIF, the Trending GIFs tile's GIF, and when the answer came.

## `KeptHome::fetched`

When Discord's answer came, in Unix milliseconds.

## `gif_home_answer`

The home Discord last answered, read from the disk.

## `read_home`

[`gif_home_answer`] in the file given, which a test can give it.

## `keep_gif_home_answer`

Keeps the home Discord just answered, stamped with the time, so a start
within [`GIF_HOME_FRESH`] shows it without asking again.

## `write_home`

[`keep_gif_home_answer`] into the file given, which a test can give it.

## `gif_home_is_fresh`

Whether an answer that came at `fetched` is still worth showing.
