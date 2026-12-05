# `soundboard.rs`

Soundboard sounds: Discord's own, which every account may play, and each
server's. Playing one asks Discord to send VOICE_CHANNEL_EFFECT_SEND to
everyone in the call, and each client downloads the sound from the CDN
and plays it itself; nothing goes through the voice connection.
See <https://docs.discord.food/resources/soundboard>.

## `VOICE_AND_VIDEO`

`PreloadedUserSettings.voice_and_video`, and in it `soundboard_settings`,
whose `volume` is a float from 0 to 100: the slider's value on the
power curve of [`crate`]'s other volumes, 100 unless set.

## `GUILDS`

`PreloadedUserSettings.guilds`, an `AllGuildSettings`, whose `guilds`
map each server's id, or 0 for every server, to its `GuildSettings`;
their `join_sound` is a `CustomCallSound` of a sound and its server, 0
for Discord's own.

## `FAVORITE_SOUNDS`

`FrecencyUserSettings.favorite_soundboard_sounds`: the favourites, and
the same in the order the picker shows them.

## `MOST_FAVORITES`

Discord's client keeps no more favourites than this.

## `DEFAULT_VOLUME`

The soundboard's volume unless the settings say.

## `Sound`

A soundboard sound, as Discord describes one.

## `Sound::guild`

The server it belongs to; none for Discord's own.

## `Sound::volume`

How loud it plays, from 0 to 1, as whoever added it chose.

## `Sound::emoji_id`

Its custom emoji's id, or its Unicode emoji in `emoji_name`.

## `Sound::available`

False while the server lacks the boosts its slot needs.

## `parse`

A sound object from Discord, or none without an id or a name. Discord's
own sounds come without a server, or with "0".

## `parse_all`

A list of sound objects, leaving out any [`parse`] doesn't take.

## `file`

Where the sound's file is: MP3 or Ogg, at most 512 KiB.

## `Played`

Someone played a sound in a call, from VOICE_CHANNEL_EFFECT_SEND; none
for an effect without a sound, such as an emoji alone.

## `Played::volume`

The sound's own volume, from 0 to 1.

## `JoinSound`

A sound that plays as this account joins a voice channel, with Nitro.

## `JoinSound::server`

The server it's for; none for every server without one of its own.

## `JoinSound::guild`

The sound's server; none for Discord's own.

## `Settings`

What `PreloadedUserSettings` say of the soundboard, where they say:
a settings update carries only the top-level fields it changes.

## `id`

The id a settings proto keeps as `fixed64`: 0 for none.

## `read_settings`

The soundboard's settings in base64 `PreloadedUserSettings`, as READY's
`user_settings_proto` or a USER_SETTINGS_PROTO_UPDATE carries them.

## `write_volume`

Base64 settings holding the whole of `voice_and_video` from `current`,
the account's settings, with the soundboard's volume set to `volume`. A
PATCH puts each top-level field it carries in place of the old one, so
the rest of it has to come along.

## `write_join_sound`

Base64 settings holding the whole of `guilds` from `current`, with the
join sound of `server`, or of every server with none, set to `sound`,
its id and its own server's, none for Discord's own, or taken away;
the rest of each server's settings as they were.

## `read_favorites`

The favourite sounds in base64 `FrecencyUserSettings`, in the order the
picker shows them; `None` when the settings don't say.

## `write_favorites`

Base64 `FrecencyUserSettings` holding only the favourite sounds, in
order, which a PATCH puts in place of the old.

## `tests::settings`

Settings with the custom status, a server's own settings with a
channel's in them, and the AFK timeout beside the soundboard's.
