# `playback.rs`

The video playing in the conversation view: its file downloading to disk,
the worker playing it as it does ([`crate::video_player`]), and what the
UI shows of it. One plays at a time; dropping it stops it and deletes
the file.

The file downloads in parts, with HTTP Range requests, as a browser
plays a video: from its start, and from wherever the worker waits for
bytes far from those arriving. An MP4 whose index comes after its
pictures, as OBS and many recorders write them, opens once its last bytes
arrive instead of the whole file; moving ahead plays from there. The gaps
fill in after.

## `NEAR`

A byte the worker waits for this far ahead of the part arriving comes
with it, rather than from a part of its own.

## `LEAST_RUN`

A part asked for where the worker waited runs at least this far before
another wait moves the download, so a file whose sound lies far from its
pictures still downloads.

## `TELL_EVERY`

The worker hears of bytes that arrived this often, or once this many
wait to be told.

## `Playback::arrivals`

What the download tells the worker: bytes arrived, then the end.

## `Playback::needs`

Where the worker waits, for the download.

## `Wake`

What woke a playing video.

## `Playback::start`

Starts downloading a video into a file in `directory`, and playing it
as it arrives. `fetch(from, to)` asks for its bytes from `from`, up
to `to` when given. `size` is the file's, when known before.

## `Playback::wait`

Waits for the worker or the download. Cancel safe.

## `Playback::handle`

Takes what woke it. False once it stopped.

## `Playback::stopped`

The worker's gone; what it showed stays, with why.

## `Playback::command`

Applies one of the person's controls.

## `turn`

Sets how loud a video plays; 0 mutes it, keeping its level for when
it's unmuted.

## `gain`

What the video's sound is multiplied by. Loudness is heard roughly as
the square of the slider's travel, so its middle sounds half as loud.

## `next`

The next message, or never once they ended.

## `Download`

The video's file as it downloads, in parts, into the file the worker
reads.

## `Download::ranges`

What arrived.

## `Download::size`

The file's size, once known.

## `Download::told`

Bytes that arrived the worker hasn't heard of, and when it last did.

## `Download::run`

Downloads the whole file, going where the worker waits, and returns
its size.

## `Download::next_gap`

The next bytes to fetch after `at`, then from the start; none once
the file is whole.

## `Download::write`

Writes bytes that arrived at `at`, where the file is, telling the
worker of them soon.

## `Download::tell_worker`

Tells the worker of the bytes that arrived since it last heard.

## `tests::Asked`

What a served file was asked for: where each part starts and ends.

## `tests::Served`

A part of a served file, its chunks in memory.

## `tests::served`

A file served in parts, as Discord's CDN serves them or, `ranged`
false, as a server that sends the whole file whatever it's asked.
Its parts come 64 KB at a time, and it records what it was asked.

## `tests::download`

Downloads `file` from `served`, the worker first waiting at `needs`,
and gives back what was asked for, what the worker heard and the
file as it ended up on disk.

## `tests::heard`

What the worker heard arrived, joined.
