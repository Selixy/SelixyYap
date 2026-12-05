# `voice.rs`

Discord voice: a call over SelixyYap's own voice connection
(`call_connection.rs`), with DAVE, using the voice server the gateway
assigned. Cameras go both ways in the same connection
(`call_video.rs`).

## `MOVE_GRACE`

How long a call whose voice connection Discord ended waits for Discord
to say where it moved the call, before the call ends.

## `CHANNELS`

Received audio is interleaved stereo.

## `FRAME`

Samples per channel in one 20 ms frame.

## `Listener`

Receives a call's audio and connection changes, on the call's thread.

## `Listener::tick`

Every 20 ms: each speaking user's decoded audio, as interleaved stereo
at 48 kHz, by Discord user id.

## `Listener::disconnected`

The voice connection dropped.

## `Listener::on_call_thread`

Once, on the call's thread, before it connects. The thread decodes
and mixes what plays, so this can raise its priority.

## `Surplus`

Watches a queue of audio filled on one clock and played on another,
which never run quite together: a sender's sound card and the call's
ticks, or the ticks and the speakers. When the filling one runs fast the
queue grows a frame at a time, and the delay with it; this says when a
frame can go, once the queue has had frames to spare for a whole window.

## `Surplus::fewest`

The fewest frames that waited as one was taken, in this window.

## `Surplus::counted`

Frames taken in this window.

## `Surplus::spare`

The fewest that waited in the last whole window.

## `Surplus::cushion`

How many wait as one is taken while frames keep time: a jitter
buffer's cushion, which isn't surplus.

## `SURPLUS_WINDOW`

Frames are counted in windows of this many: 1 s.

## `SURPLUS`

When this many frames more than the cushion waited throughout a window,
more than the lateness of their arrivals needed, a quiet one goes.

## `SURPLUS_MOST`

With this many more than the cushion, a frame goes quiet or not.

## `Surplus::default`

A queue with no cushion of its own but the frame that comes while
the last plays.

## `Surplus::with_cushion`

A queue that keeps `cushion` frames waiting as one is taken.

## `Surplus::note`

Notes how many frames wait as one is taken to play.

## `Surplus::skips`

Whether to skip the frame just taken, for the next: at most one a
window, and only a `quiet` one unless the queue is long.

## `Call::sending`

The microphone, once it plays.

## `Call::server_id`

The server, or the DM, the connection identifies with.

## `Call::video`

Everyone else's camera frames, until taken.

## `VIDEO_BACKLOG`

Cameras' frames waiting to be decoded; beyond this many, decoding is
behind and the call waits for a keyframe.

## `Call::connect`

Connects to the voice server for a channel in `guild_id`, or with
[`PRIVATE`], for a DM or group DM call.

## `Call::move_to`

Connects to `server` for `channel_id`, as when Discord moves the call
to another voice server, or someone moves this account to another
channel of the server. What plays carries on there.

## `Call::play`

Sends this input's audio from now on, replacing any before it.

## `Call::film`

Films from now on: the camera's frames, `width` by `height` at
`fps`, go to the call through the sender, encoded in
[`crate::stream_connection::SEND_CODEC`]. The camera stops when the
sender drops, or with [`Self::stop_filming`].

## `Call::want_video`

Asks for these people's cameras, by Discord user id: each at a
quality from 0 to 100, for a tile `pixels` in size. No others come.

## `Call::stats`

How the call's connection is doing, as the call measures it.

## `Call::video_frames`

Everyone else's camera frames, as they come, for one taker.

## `identity`

Who a call's connection identifies as. Its DAVE group is the channel.

## `Track`

Starts and stops a playing input, such as the microphone between words.
Stopping sends five silent frames and says this account stopped
speaking, as Discord's clients do.

## `Input`

Audio for [`Call::play`]: the microphone's buffer.

## `Microphone`

Where SelixyYap writes the processed microphone, as mono f32 at 48 kHz.

## `Microphone::dropped`

Samples dropped as too old, for the call's log.

## `MICROPHONE_BACKLOG`

At most this much microphone audio waits to be sent; older audio is dropped
so a stall never turns into lasting delay. It leaves room for the 100 ms
SelixyYap sends from just before its voice gate opens.

## `live_microphone`

A live microphone input for [`Call::play`], and its writer. The call
takes 20 ms of it every 20 ms while it plays, and sends nothing on a
tick when less than that waits, as when the writer is behind.
