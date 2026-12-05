# `declick.rs`

Takes what DeepFilterNet leaves of a mouse click under speech. A click is
a burst above 4 kHz that jumps 25 dB or more above 12 kHz within half a
millisecond, where most of its energy is; speech's sounds there, such as an
"s" or a "t", are weaker against the rest of the voice and come on slower.
The suppressor turns a click down about 27 dB under speech, which still
leaves it as loud as the voice above 4 kHz in a quarter of clicks. So the
click is found in the suppressor's input, and when it comes out, 30 ms
later, the band above 4 kHz is held for up to 30 ms to the level it had
just before. Below 4 kHz, and everything outside clicks, passes as it was,
[`DELAY`] later: the bands are split by a linear-phase filter, since one
that shifts phase leaves much of a click between 4 and 10 kHz.

## `FRAME`

Samples in a frame the levels are measured over: 0.5 ms at 48 kHz.

## `CONTEXT`

Frames before a click that its context is measured over, ending 1 ms
before it: 10 ms.

## `JUMP`

A click: the band above 4 kHz this many dB over its context, the band
above 12 kHz this many over its own, and the band above 12 kHz within this
many dB of the whole. Tuned on recorded mouse clicks over two readers'
speech: 107 of 121 clicks found. Eight more readers' speech set it off 1.2
times a minute; the prototype's first try, at -35 dB and a 15 dB jump, 14
times.

## `FLOOR`

Quieter than this, in dBFS, the band above 4 kHz is never a click.

## `LONGEST`

The most frames a click's band is held down for: 30 ms.

## `RAMP`

Samples over which the band's gain moves to each frame's.

## `TAPS`

Taps of the linear-phase high-pass that splits the output's bands, and
the samples it puts the output behind: 1 ms.

## `split`

A windowed-sinc high-pass at 4 kHz, with a Hamming window.

## `HighPass`

A fourth-order Butterworth high-pass, as two second-order sections.

## `Declicker::lag`

How many frames the suppressor's output is behind its input.

## `Declicker::high`

The input's bands above 4 and 12 kHz, and its whole level, per frame,
newest last, in dBFS.

## `Declicker::heard`

Input frames heard, and the first a click may start at again.

## `Declicker::found`

Clicks found, as the output frame each starts at.

## `Declicker::out_history`

The output's last samples, newest last, the high-pass that takes its
band above 4 kHz, the band's levels, newest last, and the frame it's
held down to a ceiling until.

## `Declicker::new`

For a suppressor `lag` samples behind its input.

## `Declicker::input`

Hears the suppressor's input, in 16-bit range, for clicks.

## `Declicker::find`

Looks for a click starting two frames back, now that the frames
after it, where it peaks, have come.

## `Declicker::output`

Holds down the band above 4 kHz of the suppressor's output, in place,
where clicks come out, and puts it [`DELAY`] samples later.

## `tests::hiss`

A block of quiet hiss, made the same each time.
