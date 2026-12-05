# `soundboard.rs`

Discord's soundboard in a call: which sounds this account may play,
playing one for everyone, hearing it first, its favourites, its join
sound, and hearing the sounds others play. Discord only passes on who
played what; each client downloads the sound and mixes it into its own
speakers, which [`crate::discord_audio::Hearing`] does here, so echo
cancellation hears it too.

## `LONGEST_SECONDS`

Discord takes sounds up to 5.2 s; anything longer is cut there and a
little after, so a file that claims more can't fill the memory.

## `KEPT_FILES`

What the downloaded files kept for playing again may take: a few dozen
typical sounds.

## `Soundboard`

The soundboard of one call, from joining until leaving.

## `Soundboard::defaults`

Discord's own sounds, once they came.

## `Soundboard::servers`

The sounds of each server asked for, by server.

## `Soundboard::favorites`

The account's favourite sounds, in order.

## `Soundboard::shown`

What may be played as of the last [`Self::groups`]; none until it
runs, and again once the sounds change.

## `Allowed`

Which sounds this account may play in the call.

## `Allowed::everywhere`

Its servers' sounds, as with Nitro, rather than only the call's.

## `Soundboard::start`

Asks for the sounds this account may play in a call in `guild`, or
with [`PRIVATE`] a DM's: Discord's own, the server's, and with Nitro
every server's, which Discord's client asks for as a call connects.

## `Soundboard::favorite`

Adds the sound `id` to the favourites, last, or takes it out: the
favourites to keep, if they changed. Discord keeps at most
[`MOST_FAVORITES`].

## `Soundboard::set_server`

A server's sounds, all of them, as Discord sent them.

## `Soundboard::changed`

A server's sound that was added or changed; one of a server not
asked for is left out.

## `Soundboard::find`

The sound with this id, if this account may play it in the call.

## `Soundboard::groups`

The sounds to offer in the call, when they changed since last asked,
or what may be played did: none where the call has no soundboard.

## `Soundboard::play`

Plays the sound `id` into the call at its own `volume`, downloading
it unless this call played it already.

## `gain`

The gain the account's soundboard volume plays sounds at, on top of
their own; Discord keeps it already on its slider's curve.

## `join_sound`

The join sound the account's settings give a call in `guild`: the
server's own, else the one for every server, which a DM's call plays.

## `nitro`

Whether this account has Nitro, which plays any of its servers' sounds.

## `allowed`

Which sounds this account may play in `channel`, or none where it may
play none: in a server's voice channel it needs Speak and Use Soundboard,
as Discord's client checks; a DM's call always has one.

## `playable`

Whether `sound` may play in a call in `guild`: Discord's own anywhere,
a server's in its own voice channels, and with Nitro anywhere; never
while the server lacks the boosts its slot needs.

## `Files`

The files this call downloaded, the latest last.

## `decode`

A sound's file, MP3 or Ogg, as 48 kHz interleaved stereo, decoded by the
decoding worker (`sandbox`).
