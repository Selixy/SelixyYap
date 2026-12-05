# `camera.rs`

Cameras: listing them, and capturing one for a call or a Go Live stream.
Linux and Windows capture with libwebrtc's capture module
(`native/camera.cc`), through V4L2 and DirectShow, which converts each
frame into the same two I420 buffers.

`SELIXYYAP_CAMERA_TEST_PATTERN=1` adds a camera that films moving colour bars,
for tests and screenshots on machines without a camera, and
`SELIXYYAP_CAMERA_TEST_DELAY_MS` makes it as slow to open as a real one.

## `WIDTH`

The largest picture captured, and how often: 720p at 30 a second, as
Discord's client films without Nitro and LiveKit's default camera does.
Tiles in a call show less than this; the encoder sends this much.

## `TEST_PATTERN`

The test pattern's id and name, and its size.

## `Sink`

What a camera's pictures go to, on the camera's own thread. The planes
last until it returns.

## `Size`

The largest picture a camera gives, and how many a second: width,
height, frames.

## `Opening`

A camera opening for a call, until its first picture: see
[`Camera::start`].

## `opened`

The camera opened, or never while none is opening.

## `list`

The cameras on this system, without opening any of them.

## `native`

libwebrtc's capture module, through `native/camera.cc`.

## `native::list`

Adds each camera, from one look at the devices: each look opens
every video device the system has.

## `native::Camera`

A camera filming through the module until dropped.

## `native::Camera::_sink`

Where the module sends pictures; it must outlive the camera.

## `Camera`

A camera filming until dropped.

## `Camera::thread`

The thread that films, told to stop through the flag: the test
pattern's, or on Windows the one holding the native camera.

## `Camera::open`

Starts filming with the camera `id`, or the first one, sending its
pictures to `sink`, at a call's size: [`WIDTH`] by [`HEIGHT`] at
[`FPS`].

## `Camera::open_at`

As [`Self::open`], with pictures at most `size`: a camera filming
larger is scaled down to fit. The test pattern keeps its own size.

## `Camera::start`

Opens the camera `id`, or the first, as [`Self::open`] does, but on a
blocking thread, once `replaced` has closed there. Resolves when the
first picture has gone to `sink`, which can be a while after the
camera opens. Dropped before that, it closes the camera.

## `Camera::native`

DirectShow's objects live in a COM apartment that the module joins
on the thread opening the camera, and leaves on the one closing it.
A thread of the camera's own does both, so no other thread's COM
apartment is joined or left by mistake.

## `Camera::spawn`

Runs `film` on the camera's thread until it returns; it's told to
stop through the flag, and woken if parked.

## `Camera::pattern`

Films moving colour bars at 30 frames a second.

## `tests::films_a_real_camera`

Films the first real camera for a second, or the first whose name
holds `SELIXYYAP_TEST_CAMERA`: run with a camera, or a V4L2 loopback
device something writes to.
