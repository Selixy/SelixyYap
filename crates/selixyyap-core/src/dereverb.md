# `dereverb.rs`

Takes a room's late reverberation out of the microphone, by online
weighted prediction error (WPE; Yoshioka and Nakatani 2012, in the
recursive least squares form of Caroselli et al. 2017). In each frequency
band, the reverb a 20 ms frame carries is predicted from the frames
[`DELAY`] to [`DELAY`] + [`TAPS`] before it and subtracted; the prediction
follows the room as it changes. Early reflections, which the voice needs to
sound whole, stay. Output is one 10 ms block behind input.

## `BLOCK`

10 ms at 48 kHz, the microphone's block and the frames' hop.

## `DELAY`

Frames skipped before the prediction starts: the first 20 ms of a room's
response are early reflections, left in.

## `TAPS`

Frames the prediction draws on: 200 ms of history. 10 took a third less
reverb out; 30 no more than 20.

## `FORGET`

How much each frame's statistics carry to the next: about 5 s of memory.
Shorter memory took more out of speech in noise.

## `BANDS`

The bands it works on: up to 5 kHz, where a room's sound on a voice is.
Up to 24 kHz took no more reverb out, at 1.7 times the cost.

## `FLOOR`

Below this power, in full scale, a band is silent and the prediction
holds still rather than drifting.

## `Band`

One frequency band's prediction filter and the inverse of its history's
weighted correlation.

## `Band::frame`

Takes the predicted reverb out of what a frame heard in this band,
given the band's past frames from [`DELAY`] back, and learns from it.

## `Dereverb::window`

Square-root Hann, for analysis and synthesis both: at half overlap
they add back to the input.

## `Dereverb::input`

The last two blocks of input, and the frame's second half waiting to
be added to the next.

## `Dereverb::history`

The bands' past spectra as heard, newest first, and the last frame's
power in each.

## `Dereverb::block`

Takes the late reverb out of 10 ms of mono, in 16-bit range, in place.
