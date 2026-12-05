# `picture.rs`

Moving pictures shown in the window, such as a camera in a call: each is
made at the size it's shown, straight into memory the UI shows without a
copy, in a few buffers [`Feed`] reuses frame after frame.

## `RawPicture`

A picture's planes as native code lays them out; see `native/picture.c`.

## `I420`

An I420 picture's planes, borrowed from whoever made it.

## `I420::strides`

Bytes a row of luma, then of each chroma plane.

## `I420::from_raw`

The planes `raw` points at, or none for an empty picture.

##### Safety
`raw`'s planes must hold its height in rows of luma and half as many
of each chroma plane, at its strides, for `'a`.

## `I420::to_rgba`

Writes the picture scaled to `width` by `height` as RGBA into `rgba`,
`width * 4` bytes a row, scaling through `scratch`, which it sizes
once and keeps for the next picture.

## `fit`

The size a `width` by `height` picture takes to fit inside `bounds`,
keeping its shape, never larger than it is, at even sizes.

## `Turn`

How a picture turns to stand upright: quarter turns clockwise, then a
flip left to right, as a phone's camera says of each frame.

## `Turn::turns`

Quarter turns clockwise, 0 to 3.

## `Turn::upright`

The upright size of a `width` by `height` picture.

## `turn_quarter`

Turns `width` by `height` RGBA pixels a quarter clockwise (`turns` 1) or
three quarters (3) into `upright`, `height` by `width`.

## `FrameBuffer`

Memory a frame's RGBA pixels are made in, which the UI shows as it is.

## `FrameBuffer::pixels_mut`

The pixels to write, `width * 4` bytes a row.

## `Plain`

A frame buffer without a UI: a plain vector.

## `MakeFrame`

Makes a buffer for a `width` by `height` frame.

## `set_frame_buffers`

Makes every frame buffer with `make` from now on: the UI's own kind, so
it shows them without a copy.

## `set_frame_wake`

Calls `wake` each time any feed has a new frame for the UI to take, from
the thread that made it: a UI that draws only when told can wait for
frames rather than look for them. A stream worker's frames wake it too,
from the thread that reads the worker's reports (see
[`crate::frames`]).

## `wakes_for_frames`

Whether the UI asked to be woken for each frame.

## `frame_made`

Tells the UI a frame is there to take, if it asked.

## `BUFFERS`

The most buffers a feed keeps: one being written, one waiting for the
UI, the one on screen, and the one before it, which the renderer may
still hold until it draws the new one.

## `Feed`

One place on screen a moving picture shows, such as someone's tile in a
call: the size the UI shows it at, and its newest frame. Whoever makes
the pictures writes frames at that size; the UI takes the newest when it
draws. Neither waits on the other for longer than a swap.

## `Shared::shown_at`

The size shown, in pixels, as width and height in a word; zero while
it isn't on screen.

## `Shared::large`

Whether it shows large, as the call's focused tile.

## `Shared::shown`

Told whenever the size shown changes, or whether it's large, for a
sender to match.

## `Buffers::fresh`

Written and not taken yet.

## `Buffers::shown`

On screen, and the one before it.

## `Buffers::made`

Buffers made, including the one being written.

## `Feed::watched`

A feed that tells `shown` whenever the size it shows at changes, or
whether it shows large, so whoever sends its pictures can send them
to match, or stop.

## `Feed::show_at`

The UI shows the feed at `width` by `height` pixels, or nowhere.

## `Feed::show_large`

The UI shows the feed large, as the tile in focus, or not.

## `Feed::shown_large`

Whether the UI shows the feed large.

## `Feed::shown_at`

The size the UI shows the feed at, in pixels, while it's on screen.

## `Feed::size_for`

The size a `width` by `height` picture is made at for this feed:
fitted inside where it shows. None while it isn't on screen.

## `Feed::write`

Makes the next frame, `width` by `height` RGBA pixels, with `fill`.

## `Feed::sink`

Writes each picture it's given into this feed, at the size it shows.
Off screen, pictures go nowhere.

## `Feed::mirrored_sink`

As [`Self::sink`], mirrored, as people see themselves: a camera
filming its own person shows them as a mirror would.

## `Feed::turning_sink`

As [`Self::sink`], each picture turned upright as it says first, as
a phone's camera sends them, and made at the size the upright
picture fits where it shows. An upright picture costs nothing more;
one turned a quarter is scaled into a buffer of the shown size, kept
while pictures come turned, and turned from there into the frame.

## `Feed::take`

Calls `show` with the newest frame, if one came since the last call.
The UI shows it until the next frame it takes.

## `Feed::release`

Lets go of every buffer, as when the picture leaves the screen. The
UI keeps its own handle on what it shows.

## `tests::a_turning_sink_shows_pictures_upright`

A picture sent on its side shows upright, at the size the upright
picture fits the tile, and upside down or flipped as it says.
