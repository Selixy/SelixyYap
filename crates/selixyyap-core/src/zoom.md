# `zoom.rs`

Zooming the whole window, as browsers do: Ctrl with + or -, or with the
scroll wheel, steps through [`LEVELS`], and Ctrl+0 returns to 100%.

The zoom multiplies the display's own scale factor: text, spacing and
pictures all grow together, and the layout gets fewer logical pixels to
fill. What a key or the wheel asks for and where the levels stop are here;
each window toolkit reads its own events into them and draws at the level.

## `LEVELS`

The zoom levels, smallest first: 5% apart up to 150%, where small changes
matter most, then 10% apart.

## `MIN_WIDTH`

The least logical size SelixyYap's window lays out in, the window's
`MIN_SIZE` (the window's minimum size). Zooming in stops before
the window would have to grow to fit it.

## `PIXELS_PER_STEP`

Touchpads scroll in pixels, many events to a swipe; this much scrolling
makes one step.

## `Step`

What Ctrl and a key or the wheel asked for.

## `KeyPlace`

Where a key is, for the keys that zoom whatever they type: the keypad's
+ and -, and the 0 key's place.

## `key_step`

The step a key asks for with Ctrl held. The typed character decides, so
any keyboard layout's + and - work; the keypad's keys and the 0 key's
place work too, for layouts whose 0 key types something else.

## `Wheel`

The scroll wheel with Ctrl held: a mouse's notch is a step, a
touchpad's many small scrolls one step for each [`PIXELS_PER_STEP`].

## `Wheel::scrolled`

Scrolling not yet worth a step, in pixels; positive scrolls up.

## `Wheel::lines`

A wheel's notches, positive up: a step, unless it's none.

## `Wheel::pixels`

A touchpad's pixels, positive up: a step once there are enough.

## `Wheel::reset`

Ctrl went up, or the window lost the focus.

## `stepped`

The level a step leads to from `level`, no further in than `most`.

## `saved`

A saved level, if it's one of [`LEVELS`]; else 100%.

## `most`

The furthest the window can zoom in at its physical size and its
display's scale factor before its layout would need more room.

## `display_scale`

The display's own scale factor, which the zoom multiplies: the one of
the monitor the window is on, if it says, else the window's. They can
differ on Windows, where a compatibility setting, HIGHDPIAWARE, holds
the process to the primary display's density: the window then keeps
naming that scale on the other displays and is sent no
ScaleFactorChanged there, while each monitor still names its own.
