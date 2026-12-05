# `volume.rs`

How loud each person sounds in calls, and their stream's sound, as the
gain they play at: 1.0 as they come, 0.0 silent, up to [`MAX`]. People are
named as their network does, by Discord user id or Matrix user id. The UI
remembers the choices and sets them here; the calls' audio reads them as
it plays. Its sliders show them on Discord's scale; see [`from_slider`].
The microphone's volume and the speakers' apply to every call on top:
everyone plays at their own volume times the speakers'. Muting someone's
soundboard here silences the sounds they play, not their voice.

## `MAX`

Twice as loud, as Discord allows.

## `from_slider`

The gain of a slider at `value`, from 0 to 200, as Discord's volume
sliders map it: below 100 on a power curve, `(value / 100)^2.8`, so 50 is
about -17 dB; above it 6 dB more for each 100, so 200 is about twice as
loud. A linear slider made everything loud: 40 on Discord's is 0.077, not
0.4.

## `to_slider`

The slider value that plays at `gain`; see [`from_slider`].

## `Kind`

A person's voice, or their stream's sound.

## `Kind::default_gain`

The gain unless one is chosen: voices as they come, and a stream's
sound at Discord's default of 0.18, about 54 on the slider, since
it's played as loud as the streamer's computer makes it.

## `VOLUMES`

The volumes chosen, voices' then streams', by person; looked up by
borrowed id, as the calls' audio does for every frame.

## `MUTED`

Those muted for this account alone, as Discord's local mute does.

## `SOUNDBOARD_MUTED`

Those whose soundboard sounds this account doesn't hear.

## `MICROPHONE`

The microphone's and the speakers' gains in every call, as f32 bits.

## `set`

Sets how loud `person` sounds; the default gain forgets the choice.

## `get`

How loud `person` sounds, as chosen.

## `mute`

Mutes `person`'s voice for this account alone, keeping their volume
for when they're unmuted, or unmutes them.

## `muted`

Whether `person` is muted for this account alone.

## `mute_soundboard`

Mutes the soundboard sounds `person` plays, for this account alone, or
unmutes them; the sounds they play from then on.

## `soundboard_muted`

Whether `person`'s soundboard sounds are muted for this account.

## `heard`

How loud `person` plays: as chosen, times the speakers' volume, or
silent while muted here.

## `set_microphone`

Sets how loud the microphone sends in every call, from 0.0 to [`MAX`].

## `microphone`

How loud the microphone sends; 1.0, as it comes, unless set.

## `set_speakers`

Sets how loud every call plays, from 0.0 to [`MAX`].

## `speakers`

How loud every call plays; 1.0 unless set.

## `changes`

Changes whenever a volume or a mute does.

## `tests::SPEAKERS_SET`

Held by the tests that set the speakers' volume or depend on it.
