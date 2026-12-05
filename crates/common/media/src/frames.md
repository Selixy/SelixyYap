# `frames.rs`

Video frames from the stream worker to the UI, through a memory-mapped
file both processes open. Three slots make a triple buffer: the worker
fills its back slot and swaps it into the middle; the UI swaps the middle
out when it's newer than what it shows. Neither waits for the other, and
neither reads a slot the other is writing.

The file lives in the runtime directory, which is memory on Linux, and is
removed once the worker has it open, so the memory returns when both
processes let go. Windows won't remove a mapped file, so there it's a
temporary file, kept in memory while it fits, that goes once the last
process closes it.

## `FRESH`

Set beside the middle slot's index when the worker put a frame there that
the UI hasn't taken.

## `Header`

The header at the start of the file; slots follow it.

## `Header::middle`

The middle slot's index, with [`FRESH`].

## `Header::sizes`

Each slot's frame size, as width and height in pixels.

## `Header::times`

When each slot's frame shows in a video file, in milliseconds.

## `FRAME_LINE`

The line a worker writes among its reports after each frame, while the
UI asked to be woken for frames ([`crate::picture::set_frame_wake`]):
the UI's side reads the slots without a wake of its own, so the reports'
pipe brings it.

## `tell_each_frame`

Calls `tell` after each frame a [`Writer`] shows, from the thread that
wrote it.

## `capacity`

The largest frame `width` by `height` RGBA pixels fit in.

## `Frames`

The UI's side: it creates the file and shows the newest frame.

## `Frames::front`

The slot the UI reads, while it reads it.

## `Name`

What keeps the file's name until [`Frames::unlink`].

## `Name::_file`

Opened to delete the file once every process closes it.

## `Frames::create`

Creates a file for frames up to `width` by `height` pixels.

## `Frames::path`

Where the worker opens the file, until [`Self::unlink`].

## `Frames::unlink`

Removes the file's name once the worker has it open. On Windows the
name stays until both processes close the file.

## `Frames::take`

Calls `show` with the newest frame's width, height and RGBA pixels,
if one arrived since the last call.

## `Frames::take_timed`

As [`Self::take`], with when the frame shows in a video file.

## `Writer`

The worker's side: it fills frames.

## `Writer::fits`

The largest frame, in pixels, that fits.

## `Writer::write`

Writes a frame with `fill`, which gets its RGBA pixels, then shows it.

## `Writer::write_timed`

As [`Self::write`], for a frame of a video file showing at `time_ms`.
