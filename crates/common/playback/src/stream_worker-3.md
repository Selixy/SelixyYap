# `stream_worker.rs` (3)

## `Capture::start`

Starts capturing `source`, fitting its frames in `max_width` by
`max_height`; where [`portal_picks`], a screen or window the system's
dialog picks.

## `Capture::camera`

Films with the camera `id` into the sink, at the stream's size and
frame rate at most. Each picture goes into a buffer kept for the next.

## `Capture::capture_frame`

Asks a screen's or window's capturer for a frame; a camera sends its
own.

## `copy_planes`

Copies a camera's picture into `picture`, of the same size.

## `picture_of`

A captured frame as an I420 picture of its size.

## `GLANCE_WAIT`

How long [`glance`] waits for a picture of a screen that isn't black,
before showing the last it took, or none.

## `glance`

Takes a picture of each of `screens`, as [`Job::Glance`] asks. A screen
that gives none goes without, and the rest still come.

## `glance_at`

A picture of the screen listed by `id`, at its own size.

## `base64_pixels`

Pixels in a report as base64: a third bigger than they are, where JSON's
array of numbers would be up to four times.

## `HARDWARE`

Whether streams encode on the GPU where it has an encoder: Settings'
choice, on until the UI says.

## `set_hardware_encoding`

Encodes streams started from now on with the GPU's encoder, or not.

## `Worker`

SelixyYap's handle on a running worker. Dropping it stops the worker.

## `Worker::child`

Shared with the thread reading its reports, which waits on it when
it ends without saying so.

## `Worker::share`

Starts sharing `source`, with frames for the UI in a new [`Frames`].

## `Worker::glance`

Starts taking pictures of `screens` for the share menu, each fitting
`width` by `height`. They come as [`Report::Screen`]s, then
[`Report::Ended`].

## `Worker::watch`

Starts watching the stream at `server`, with pictures for the UI in a
new [`Frames`].

## `Worker::play`

Starts playing the video file at `file`, which may still be
downloading, with pictures that fit `width` by `height` for the UI in
a new [`Frames`].

## `Worker::tell`

Tells a playing video worker what to do.

## `Worker::hear`

Tells a watching worker whether to play the stream's sound.

## `Worker::volume`

Tells a watching worker how loud to play the stream's sound.

## `Worker::send`

Hands the worker the server Discord started the stream on.

## `Worker::switch`

Tells a sharing worker to share `source` in place of what it shares.

## `Worker::start`

Tests run from their own binary, so they name SelixyYap's.

## `running_selixyyap`

The SelixyYap that's running, to start as the worker. On Linux that's
`/proc/self/exe`, which still opens after a rebuild or an update replaced
SelixyYap's file, where its path names a deleted file; it also keeps the worker
the same version as the window it talks to.

## `Last`

What a worker's reports last said about its job, to log if it ends
without saying why.

## `Last::encoder`

The encoder's engine and codec, once a share reports how it goes out.

## `Last::size`

The size reported, or the size the job fits in until one is.

## `Last::log`

Warns that the worker ended without a [`Report::Ended`], and how.
What it wrote to standard error before that is already in the log,
through [`crate::logging::for_worker`].

## `exited`

How the worker ended, once its output closed: it has exited by then, or
is about to.

## `how`

An exit status for the log: the signal that killed it on Unix, such as
`signal=11 (SIGSEGV)`, or its exit code.

## `signal_name`

The name of a signal that commonly ends a process.

## `tests::a_worker_that_dies_says_how`

A worker that dies without a [`Report::Ended`] logs a warning with
how it ended and the job it had, and the UI still gets the popup's
error.

## `tests::Logged`

Collects a test's log.

## `tests::offers_the_gpus_codecs_first`

With the GPU, AV1 and H265 before H264 where they open, and an
encoder for the first; without it, H264 alone, on x264.

## `tests::the_portal_picks_only_in_a_wayland_session`

The portal picks where libwebrtc captures through it: in a Wayland
session, and not on X11, as on XFCE, nor where no Wayland display is
named, where libwebrtc captures through X11.

## `tests::glances_at_the_listed_screens`

Takes a picture of each listed screen, as the share menu shows them.
On Linux, X11 lists them: a private X server, as from `env -u
WAYLAND_DISPLAY XDG_SESSION_TYPE=x11 xvfb-run`, with a window as the
next test says.

## `tests::shares_a_listed_screen_and_window`

Lists what there is to share, shares the first screen and the first
window for a moment each, then switches from the screen to the window.
Under Xvfb, as above, it needs a window with a title, and the
`WM_STATE` and `_NET_WM_WINDOW_TYPE` a window manager would give it:
without them libwebrtc's X11 capturer lists no window, or asks for a
property X doesn't know and Xlib ends the process.
