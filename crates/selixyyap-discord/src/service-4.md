# `service.rs` (4)

## `Live::ServerStickers`

A server's stickers, as GUILD_STICKERS_UPDATE gives them all, for
Stickers while it's open.

## `Live::SoundboardSounds`

A server's soundboard sounds, all of them: Discord's answer to
[`Discord::request_soundboard`], or GUILD_SOUNDBOARD_SOUNDS_UPDATE.

## `Live::SoundboardSound`

A server's sound was added or changed.

## `Live::SoundboardSoundDeleted`

A server's sound was deleted, by id.

## `Live::SoundPlayed`

Someone played a sound in a call this account is in, this account
among them.

## `Live::FavoriteSounds`

The account's favourite sounds, all of them in order, as another
client or this one changed them.

## `VoiceServer`

What a call needs to open the voice connection Discord assigned.

Leaves out the token, which no log should show.

## `Request::Reconnect`

Connect again now, ending the wait after a lost connection.

## `Request::OpenThread`

A thread about to open, from its channel object, for the tracker to
know and list: in place of the channel on screen, or beside it.

## `Request::thread`

Its channel object; none for one the server's snapshot has.

## `Request::Beside`

The thread shown beside the channel on screen, or none.

## `Request::Members`

Asks for these members' server profiles; with `reply`, says when
they arrived.

## `Request::CustomStatus`

The custom status changed in the settings; this session shows it.

## `Request::Status`

The status changed in the settings; this session shows it.

## `Request::ShowGame`

Sharing the game played changed in the settings.

## `Request::Display`

How things show changed in the settings.

## `Request::Inactive`

Nobody has used SelixyYap since then, in Unix milliseconds, or someone
is using it again; and whether it may show idle.

## `Request::Session`

This gateway session's id, from READY.

## `Request::Soundboard`

Asks for these servers' soundboard sounds.

## `Request::ServerList`

The server list moved, shown before Discord confirms it; `reply`
gives how it was.

## `Request::Place`

Channels and categories moved, shown before Discord confirms it;
`reply` gives where they were.

## `ChannelSettings`

What a channel's dialog edits; see [`Discord::channel_settings`].

## `FeedPlace`

A handle to the connection. It ends when every handle is dropped.
Where the Activity panel's feed last left off.

## `FeedPlace::token`

What the next request sends.

## `FeedPlace::stale_after_ms`

How long after Discord says it's stale to ask again.

## `Discord::profiles`

Profiles fetched lately, oldest first.

## `Discord::tag_servers`

Servers' profiles fetched lately for server tags' cards, oldest first.

## `Discord::feed_place`

Where the Activity panel's feed last left off.

## `Discord::notes`

This account's notes it has read, by user: none is an empty text. The
session keeps them current; see [`session::Shared::notes`].

## `Discord::effects`

Profile effects fetched lately, oldest first.

## `Discord::frames`

The layers of the profile frames asked for, by SKU; none for one the
shop has no frame for. They're a few addresses each.

## `Discord::listed_threads`

The threads a list of a channel's threads found, by id, while it's
open: one opens from what Discord gave rather than asking again.

## `Discord::new_dms`

New DMs started lately, which Discord limits; see [`Self::dm_with`].

## `Discord::application_icons`

The addresses of the icons of applications activities showed, by
id; none for one without an icon.

## `Discord::mfa`

Requests held back for two-factor authentication, waiting for the
person; see [`Self::stepping_up`].

## `Discord::default_sounds`

Discord's own soundboard sounds, once a call asked for them: Discord's
client asks once a session too.

Discord's own soundboard sounds, asked for the first time only.

## `Discord::commands`

The command indexes fetched, until Discord says they changed; see
[`Self::command_index`].

## `Discord::autocompletes`

The newest autocomplete, the only one whose answer is wanted.

## `Discord::status_writes`

Changes to the status settings on their way; see
[`Self::change_status_settings`].

## `Discord::appearance_writes`

The same for the settings' `appearance` and `text_and_images`.

## `StatusWrites`

This account's changes to the settings' `status` on their way.

## `StatusWrites::sending`

Held through each PATCH, so they go one at a time.

## `PendingStatus::status`

`status` with this session's changes, and the snapshot's it started
from: once Discord sends other settings, changes start from those.
