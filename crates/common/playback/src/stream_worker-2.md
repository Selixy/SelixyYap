# `stream_worker.rs` (2)

## `Control::Size`

Draw the video's pictures to fit this.

## `Control::Arrived`

These bytes of the video's file arrived, `from` up to `to`; `size`
is the whole file's, once known.

## `Control::Downloaded`

The video's file finished downloading, with this size; none when the
download failed.

## `Report::Ready`

The worker opened the frames file.

## `Report::Sharing`

Frames are flowing, at this size after scaling.

## `Report::Streaming`

Sharing: the video reaches the stream server. Watching: the first
picture is on screen.

## `Report::Sending`

Sharing: how the stream goes out, once a second while it's live.

## `Report::Preview`

Sharing: a preview of the stream for Discord to show, a JPEG as a
data URI. The first comes once a picture isn't black, then one every
5 minutes, as Discord's client sends them.

## `Report::Opened`

The video file opened: how long it plays, when it says, its
pictures' size, and whether its sound plays.

## `Report::Needs`

The video waits for this byte of its file, which hasn't arrived.

## `Report::Finished`

The video played to its end, and waits there.

## `Report::Screen`

A picture of the screen [`shareable`] listed by `id`, for
[`Job::Glance`]: RGBA pixels, `width` by `height`.

## `Report::Ended`

The job ended: without an error when it was told to stop.

## `run`

Runs this process as a stream worker until its job ends.

## `Sink`

Where each frame goes: the UI's preview, then Discord once the stream
has a server.

## `Sink::server`

The server to send to from the next frame, which gives the stream its size.

## `Sink::sound`

Whether to share other applications' sound too: not for the test
pattern.

## `Sink::preview_due`

When the stream's next preview is due: from when it starts.

## `Sink::thumbnail`

A preview made but not reported yet.

## `Sink::lost`

When the stream connection ended, while Discord may still name a
server it moved the stream to.

## `Video::_sound`

Other applications' sound, while sharing a screen.

## `Video::measured`

When the stream last reported how it goes out, and the bytes it had
sent then.

## `Video::sending`

How the stream goes out, with the kbit/s sent since it last said.

## `GPU_CODECS`

The codecs only a GPU encodes, most wanted first, offered before H264
where the GPU's encoder for them opens.

## `Sink::frame`

Takes a frame at the size it's sent: the preview shows it, scaled
down to fit, and Discord gets it once the stream has a server.

## `Sink::offers`

The codecs to offer Discord, most wanted first, and an encoder for
the first: AV1, then H265, where the GPU's encoder for each opens,
then H264. Discord streams the first every viewer decodes. Each is
opened to see that it opens, and only the first kept.

## `Sink::encoder`

An encoder for the stream in `codec`, as [`Self::open`] opens it.

## `Sink::open`

An encoder in `codec`, at the stream's target, or what a stream of
`height` lines starts at before it has one.

## `Sink::check`

Takes SelixyYap's controls, reports the stream starting, and fails once
its connection ended. Gives the source a [`Control::Switch`] asked for.

## `is_black`

Whether a picture is black, as a screen is before what's shared draws:
Discord's client waits for one that isn't before sending a preview.

## `thumbnail`

A preview of a picture as Discord's client makes one: scaled down to fit
512 by 288, a JPEG as a data URI.

## `Sound`

How a watched stream's sound plays, and SelixyYap's word on hearing it.

## `watch`

Shows someone's stream: whole frames from the connection, decoded, then
scaled down if they don't fit, and plays its sound.

## `next_frame`

Sleeps until the next frame is due, or returns false once told to stop.

## `bounds`

The largest frame shared at `resolution`; screens of another shape fit
inside it.

## `fit`

The size `width` by `height` takes when scaled down to fit `max_width`
by `max_height`, keeping its shape. Codecs want even sizes.

## `to_rgba`

Converts an I420 picture into RGBA pixels of its size.

## `run_glib`

Runs what's due on GLib's main context. The portal's D-Bus replies arrive
there, and nothing else runs it in this process: without this the
dialog never opens.

## `Captured::failed`

Capture stopped for good, or a frame couldn't be sent.

## `Capture`

A capturer sending a screen's, window's or camera's frames to the sink.

## `Capture::capturer`

A screen's or window's, which gives a frame when asked.

## `Capture::_camera`

A camera's, which sends its frames from its own thread.
