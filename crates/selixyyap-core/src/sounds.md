# `sounds.rs`

SelixyYap's own short sounds for calls and messages: joining and leaving, mute and
deafen, a new message or mention, someone starting or stopping a stream,
and someone starting or stopping watching one. They come in six sets with one
character each, all in F major pentatonic so any two sound well together.
Four are synthesized as they play; two play the score on one recorded
note each, the only sound bundled.

## `SoundSet`

The instrument every sound plays on.

## `SoundSet::NewKalimba`

A recorded kalimba's pluck.

## `SoundSet::Felt`

A muffled piano.

## `SoundSet::Marimba`

A low marimba under a soft mallet.

## `SoundSet::Rhodes`

A mellow electric piano.

## `SoundSet::Glow`

Three sine waves a little apart, which shimmer.

## `SoundSet::Flute`

A recorded breathy wooden flute, shaped into a struck note.

## `SoundSet::ALL`

In the order Settings lists them, which `layout.json` doesn't depend on.

## `SoundSet::recorded`

Whether the set plays a recorded note rather than a synthesized one.

## `Sample`

One recorded note: 24 kHz mono 16-bit little-endian samples, made with
ElevenLabs' sound generator, and the note it plays at its own speed. The
score plays it faster or slower for each of its notes.

## `SAMPLE_RATE`

The rate [`Sample`]s are stored at. Recorded sets are low-passed at
[`SAMPLED_CUTOFF`], so nothing above 12 kHz is needed.

## `KALIMBA`

G4, a few cents sharp.

## `FLUTE`

Recorded near C6 and played two octaves up from the score, its own register:
from C4 the score sounds C6.

## `Sample::at`

The recording at `time` seconds played `speed` times as fast, between
stored samples by a straight line, and silent past its end.

## `Sample::voice`

One note at `hz`, `time` seconds after it starts. A recording can't
ring for less time, so `fade` below 1 fades it out sooner instead, as
the synthesized sets shorten their notes.

## `F3`

The MIDI notes the sounds use.

## `score`

A sound's notes (start in seconds, MIDI note, velocity), how much faster
than usual they fade, and its loudness against the others in dB.

## `attack`

A raised-cosine fade in over `seconds`, so notes don't click.

## `voice`

One note of `set` at `time` seconds after it starts. Lower notes ring a
little longer, as a real instrument's do; `fade` shortens them all.

## `low_pass`

A second-order Butterworth low-pass at `cutoff` Hz, in place.

## `room`

A small, dark room for each ear: 10 ms of quiet, then low-passed noise
fading by 60 dB in 0.3 s, at unit energy. The same every time.

## `SAMPLED_CUTOFF`

Where recorded sets are low-passed: the synthesized ones' 3 kHz would take
the kalimba's ring and the flute's breath, so only the top goes.

## `ROOM`

How much of the room is heard against the sound itself.

## `PEAK`

The loudest sounds peak at a quarter of full scale, 12 dB under, so twice
the volume, the slider's 200%, reaches it.

## `render`

`sound` in `set`, as interleaved stereo at 48 kHz peaking at [`PEAK`] less
its own quieting, before any volume. It ends once 40 dB below its peak.

## `gain`

A volume slider's percentage, up to 200%, as a gain. Loudness is heard on a
log scale, so the square spreads quiet settings along more of the slider.
At 200% the loudest sounds reach full scale.

## `play`

Plays `sound` once on `speaker`, a device id as in [`crate::voice::State`],
or the default output, at `volume` from [`gain`]. It's made and played on a
thread of its own, and overlaps any sound still playing.

## `play_samples`

Plays interleaved stereo samples to the end.
