# `service.rs` (10)

## `Discord::download`

Downloads a file from Discord's CDN, or a picture kept on disk.

## `Discord::download_now`

Downloads a file as [`Self::download`] does, without waiting behind
the pictures downloading: one someone opened, saved or copied, or
one whose caller keeps turns of its own, as avatars and icons do.

## `Discord::kept_picture`

The picture at `url` as it was kept on disk, if it was and it's
within `limit`: what [`Self::download`] finds without downloading.

## `Discord::application_icon`

The address of an application's icon, asked of Discord once.

## `Discord::download_into`

Downloads a file from Discord's CDN into `file` as it arrives,
returning its size, as a GIF favourite's is kept.

## `Discord::download_part`

Asks Discord's CDN for a file's bytes from `from`, up to `to`, as
[`Api::download_part`] does; a video plays while it downloads.

## `Discord::names_version`

Changes whenever a name, avatar or role that messages show changes.

## `Discord::name`

A user's name in a server: their nickname, display name or username.

## `Discord::username`

A user's username, such as `ann`.

## `Discord::avatar`

The address of a user's avatar, in a server or in DMs.

## `Discord::joined_at`

When a user joined a server, in Unix milliseconds, if Discord has said.

## `Discord::server_tag`

The server tag a user wears beside their name, if they do.

## `Discord::decoration`

The address of the decoration a user wears around their avatar, in a
server or in DMs.

## `Discord::nameplate`

The nameplate a user equips, in a server or in DMs.

## `Discord::style`

The display name style a user draws their name with, in a server or
in DMs.

## `Discord::roles`

A member's roles in a server by id, as far as they're known, shared
with what learned them.

## `Discord::search_members`

The ids of up to ten server members whose names start with `query`, whose
names, avatars and roles are known once it answers.

## `Discord::open_dm`

Opens the DM with `user`, or finds the one already open; returns its channel
id. The DM list has it once Discord's CHANNEL_CREATE arrives.

## `Discord::dm_with`

The DM with `user`: the one already listed, or one Discord opens,
which may be new. Discord limits how many new DMs with people (not
bots) an account starts, and flags one that starts many as a spammer.

## `Discord::find_people`

People to start a DM with whose names start with `query`, friends first; with
an empty query, the friends alone.

## `Discord::color`

The RGB colour of a member's name in a server: their highest coloured
role's, once their roles are known.

## `Discord::render_mentions`

[`Discord::render`], with the users and roles the message mentions and
where.

## `Discord::members_with_role`

The members known to hold `role` in a server, by user id.

## `Discord::render`

Discord Markdown for SelixyYap, with mentions, custom emoji and times as text.

## `Discord::join`

Asks Discord to join a voice channel, muted like every SelixyYap call at
first, and waits for the voice server it assigns.

## `Discord::set_self`

Shows others whether this account is muted or deafened, and whether
its camera is on.

## `Discord::go_live`

Starts sharing to the voice channel this account is in, and waits for
the server Discord assigns the stream.

## `Discord::watch`

Starts watching a stream in the voice channel this account is in.

## `Discord::end_stream`

Ends this account's stream, or stops watching someone else's.

## `Discord::request_soundboard`

Asks for these servers' soundboard sounds, which come as
[`Live::SoundboardSounds`], one for each.

## `Discord::send_sound`

Plays `sound` for everyone in the call `channel`; see
[`Api::send_soundboard_sound`].

## `Discord::favorite_sounds`

The account's favourite sounds, in the order the picker shows them.

## `Discord::set_favorite_sounds`

Keeps `favorites` as the account's favourite sounds, in place of
the old.

## `Discord::set_client_theme`

Sets the account's standard theme and client theme, for every client
of the account. The settings come back in USER_SETTINGS_PROTO_UPDATE.

## `Discord::set_developer_mode`

Turns the account's Developer Mode on or off, for every client of the
account. The settings come back in USER_SETTINGS_PROTO_UPDATE.

## `Discord::set_soundboard_volume`

Sets how loud the soundboard plays, from 0 to 100, for every client
of the account. The settings come back in USER_SETTINGS_PROTO_UPDATE.

## `Discord::set_afk_timeout`

Sets how long, in seconds, nobody uses a client before Discord takes
the account as away from the keyboard and sends its notifications to
its phone, for every client of the account.

## `Discord::set_stream_previews`

Shows others a preview of this account's streams, or leaves it out,
for every client of the account. The settings come back in
USER_SETTINGS_PROTO_UPDATE.

## `Discord::set_join_sound`

Sets the sound that plays as this account joins a voice channel of
`server`, or of any server without one of its own, or takes it away.
`sound` is its id and its own server's, none for Discord's own.

## `Discord::play_join_sound`

Has Discord play this account's join sound for the others in the
call `channel`; see [`Api::custom_call_sound`].

## `Discord::sound_file`

A sound's file, MP3 or Ogg, at once rather than behind the pictures
queued: it plays as soon as it's here.
