# `leveling.rs`

Evens out how loud your voice is in a call. Leaning towards the microphone
or away from it moves your level a few decibels; the leveler slowly undoes
that around your usual speaking level. Whispers and shouts sit much further
from it, so they pass through as they are, and so do short bursts. The
microphone's volume ([`crate::volume::microphone`]) applies with it, as one
gain that never lifts a peak into clipping.

## `set_enabled`

Turns leveling on or off for every call; it's on until this says otherwise.

## `install`

Levels the microphone in LiveKit's calls too, which WebRTC captures itself,
and sets its volume.

## `FULL_SCALE`

Samples are in 16-bit range, as WebRTC processes them.

## `SPEECH_FLOOR`

Blocks quieter than this, in RMS dBFS, are pauses or noise: they leave the
levels as they are, and the gain holds.

## `BELOW_USUAL`

Blocks this far below your usual level, such as the quiet ends of words,
don't count either.

## `RECENT`

How quickly the level of what you're saying now follows you, in seconds.

## `USUAL_START`

How quickly your usual level follows you: quickly at first, then slowly, and
more slowly still for levels far from it, so a long whisper becomes usual
only after a while.

## `SETTLING`

Speech heard before the usual level settles, in seconds.

## `STRENGTH`

How much of a drift from your usual level is undone.

## `EVEN`

Drifts up to this many dB are evened out in full; up to `WHOLE`, less and
less; and beyond it, not at all.

## `MAX_GAIN`

The most the leveler raises or lowers your voice, in dB.

## `GAIN`

How quickly the gain follows, in seconds.

## `SUDDEN`

A block this many dB above your usual level, such as a shout, lets go of
any correction this quickly, so it isn't held down.

## `CEILING`

Raising, by leveling or the volume, never pushes a peak past this.

## `Leveler`

The leveler for one microphone.

## `Leveler::gain`

The gain being approached, in dB.

## `Leveler::applied`

The linear gain the last block ended at.

## `Leveler::process`

Levels a block of about 10 ms in place and sets it to `volume`, a
linear gain. Turned off, it eases back to leaving the voice as it is.

## `Leveler::ramp`

The linear gains the block should start and end at, which it ramps
between, after noting its level. The level is heard before `volume`,
so changing it doesn't move your usual level.

## `smoothing`

The share of the way to a new value to move in `seconds`, for a change that
takes about `pace` seconds.

## `decibels`

A block's RMS level in dBFS.

## `tests::Tone`

Speech-like tone at an RMS level in dBFS, a block at a time.

## `tests::speak`

Feeds `seconds` at `level` and returns the output level of the last block.
