# `record_host.rs`

Records the private test display at 60 frames a second, for
`scripts/ui-session do 'record start NAME'`.

  record_host > frames

It asks Weston for the output's framebuffer through weston_capture_v1,
which Weston offers with `--debug`, into shared-memory buffers, and on a
steady 60 Hz clock writes the newest captured frame to standard output.
The first line is `WIDTH HEIGHT PIXEL_FORMAT`, the format as ffmpeg names
it, such as bgra; raw frames follow, top row last, as the GL renderer
reads them, so a player needs ffmpeg's vflip. A tick with no new capture
writes the last frame again, so the video lasts as long as the recording
did. SIGINT or SIGTERM ends it; it then reports on standard error how many
frames it captured, wrote and repeated.

Each capture makes Weston repaint once, so a still window captures as
often as a busy one; a frame counts as changed when its pixels differ
from the one written before it. Weston's headless backend repaints at
most every 17 ms or so, its 16 ms frame timer and a least 1 ms delay
together, so about 58.5 captures a second fill 60 ticks: a minute holds
about 90 repeats even with every repaint captured. That needs a repaint
window of a whole frame, which scripts/ui-session gives Weston; with its
default 7 ms, Weston repaints a busy display about 39 times a second.

With `--rows X0 X1` it records no video: it captures every repaint,
asking for the next capture a refresh after the one before (the output's
mode says how long that is), and writes for each
the time it completed and, for every row of the framebuffer, the sum of
its pixels' channels between columns X0 and X1, for
testing/frame_steps.py to tell from them how far a list moved each
frame. The first line is `rows WIDTH HEIGHT X0 X1`; each frame is then a
little-endian u64 of CLOCK_MONOTONIC nanoseconds, the clock of Weston's
timeline, and HEIGHT u32s, top row last as above.

It runs only on the isolated test display, as scripts/framework-input does.

## `linux::SLOTS`

Buffers: the newest frame, kept to write again, and up to two
captures in flight: one Weston reads back, and one for its next repaint.

## `linux::FAILURES`

Captures that fail one after another before the recording gives up.

## `linux::Slot::Capturing`

Asked for, as the capture numbered so, at that time.

## `linux::Slot::Done`

Captured, with a hash of its pixels.

## `linux::State::rows`

`--rows`: the columns summed for each row, and the frames summed
so far, not yet written.

## `linux::State::stopping`

Set as the recording ends: no more captures are asked for.

## `linux::State::refresh`

The output's refresh period, as its mode says.

## `linux::State::asked`

Captures asked for so far, which numbers the next.

## `linux::State::retried`

Set when Weston asks for buffers of a new size or format.

## `linux::State::pixels`

The pool's mapping, to hash a frame as it completes.

## `linux::run`

SAFETY: the handler only stores to an atomic, and the pipe size is
a plain request on standard output.

Fewer, larger writes into ffmpeg; a file or terminal refuses it.

wl_shm numbers its two oldest formats apart from DRM's codes.

SAFETY: the file is this process's own, in /dev/shm, and nothing
else resizes it while mapped.

Standard output as a file, unbuffered: frames are megabytes.
SAFETY: descriptor 1 is open for the process's life, and
ManuallyDrop never closes it.

The clock starts with the first frame.

Weston repaints, and so captures, about every frame on its own
clock. Ticks start half a frame after the first capture, so one a
little early or late still makes its tick.

Changed frames in each second of the video.

## `linux::rows_argument`

`--rows X0 X1`, if given.

## `linux::write_rows`

`--rows`: writes each capture's row sums as it completes, until
stopped.

## `linux`

Weston's GL renderer aborts when a source goes while its
read-back is under way: let the last capture finish first.

SAFETY: one valid pollfd, as the count says.

## `linux::monotonic_nanos`

CLOCK_MONOTONIC in nanoseconds, the clock of Weston's timeline.

SAFETY: `now` is a valid timespec to write.

## `linux::row_sums`

Each row's sum of its pixels' channels from column `from` to `to`.

## `linux::State::ask`

Asks for the next frame as soon as Weston can repaint for it: when
none is on its way, or when the one on its way has had its repaint
and waits on its read-back. Each capture takes one repaint, so
this asks for about one a refresh.

With --rows, the next once a refresh has passed, so it
is for the next repaint even when the read-back of the
one before takes longer than a refresh. Two asked for the
same repaint would both show it.

## `linux::newest`

The newest finished frame: its slot, the number of its capture, and its hash.

## `linux::wait`

Reads and handles Weston's events until `until`.

## `linux::ffmpeg_format`

ffmpeg's name for a DRM format's bytes in memory, little-endian.

## `linux::hash`

A fast hash of a frame's pixels, to tell a changed frame from a still one.

## `linux::State`

An older frame not yet written never will be.

## `linux::ignore`

Objects whose events the recording doesn't need.
