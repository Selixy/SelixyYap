# `voice.rs` (2)

## `JoinSound::guild`

The sound's own server; none for Discord's own.

## `SoundGroup`

A group of soundboard sounds: the account's favourites, a server's, or
Discord's own.

## `SoundChoice`

A soundboard sound, as the soundboard offers it.

## `SoundChoice::emoji`

Its Unicode emoji, or empty.

## `SoundChoice::picture`

Its custom emoji's picture.

## `SoundChoice::favorite`

Among the account's favourites.

## `SoundChoice::guild`

The server it's from; none for Discord's own.

## `Command::Camera`

Film with the camera with this id from now on.

## `Command::Video`

Turn this account's camera on or off in the call.

## `Command::GoLive`

Share a screen or window with Discord's Go Live, at this quality,
which is remembered for next time.

## `Command::SwitchLive`

Share the screen or window picked last in place of the one shared,
keeping the stream; in a Wayland session, what the system's dialog picks.

## `Command::Soundboard`

Play the soundboard sound with this id for everyone in the call.

## `Command::PreviewSound`

Play the soundboard sound with this id here only, to hear it first.

## `Command::FavoriteSound`

Add the soundboard sound with this id to the account's favourites,
or take it out.

## `Command::Watch`

Watch the participant with this id's stream.

## `Command::LeaveStale`

Remove memberships this device left in voice channels, for example
after SelixyYap was killed. Ignored during a call.

## `NAMED`

Marks a device id made from the device's name.

## `Devices`

The system's microphones, speakers and cameras.
