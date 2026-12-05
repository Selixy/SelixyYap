# `stream_connection.rs`

A Go Live stream's media connection, to the server Discord assigned the
stream: sending this account's stream, or receiving someone else's. It's
a voice connection of its own (`voice_connection.rs`), identifying with
the stream's RTC server and video. SelixyYap sends H264 and receives VP8 or
H264.

## `KEYFRAME_REQUESTS`

How often a viewer may ask for a keyframe while frames are lost.

## `SENDER_REPORTS`

How often a streamer sends an RTCP sender report.

## `LOG_EVERY`

How often a viewer logs what it received while no picture comes through.

## `RESENDS`

The most packets resent for one NACK, which can name hundreds.

## `MAX_SSRCS`

The most video SSRCs a watched stream puts frames together for.

## `BURST`

A frame's packets past the first `BURST` go out paced, at
[`pacing_rate`]: a 1080p keyframe sent at once can overflow buffers on
the way, and fills the uplink's queue.

## `ECHOED`

The sender reports the last round trips are measured against, by the
time in them a receiver report echoes.

## `pacing_rate`

The bit/s to pace a frame of `bytes` at, sending `fps` frames a second
at `target` bit/s: 2.5 times the target, as libwebrtc's pacer, but fast
enough to send the frame within two frames' time, so a keyframe doesn't
hold the frames after it until the queue before the encoder drops them.

## `schedule`

When each of a frame's packets is due, from `started`: the first
[`BURST`] at once, then the rest at `rate` bit/s.

## `max_bitrate`

The most bit/s a stream of `height` lines may take, as Discord's client
decides it: 3.5 Mbit/s up to 720p, 9 Mbit/s above. Op 12 announces it.

## `SOUNDSHARE`

Op 5's speaking flags for a stream's sound: shared sound, not a
microphone, as Discord's client marks it.

## `SEND_CODEC`

The codec every SelixyYap sender can stream in, as every other Go Live
sender known to work does. A GPU that encodes AV1 or H265 offers those
first.

## `Frame`

One encoded frame to send, in `codec`, with its time in the 90 kHz clock.

## `Sound`

One Opus frame of the stream's sound: 20 ms of stereo at 48 kHz, with
`timestamp` in samples.

## `SoundSender`

Queues the stream's sound, from a thread of the sender's own.

## `SoundSender::send`

Queues a frame of sound, dropping it if the network can't keep up.

## `ReceivedFrame`

One whole frame received, decrypted and ready to decode.

## `Shared::keyframe`

Sending: the next frame should be a keyframe. Receiving: ask the
streamer for one.

## `Shared::target`

Sending: the bit/s to encode at, as [`Controller`] decides.

## `Shared::offers`

Sending: the codecs offered, most wanted first, and whether that
changed since Discord was told. Receiving: the codecs decoded.

## `Shared::chosen`

Sending: the codec Discord chose, in op 4 and then op 14, once it
said.

## `Shared::video_bytes`

Sending: the video's bytes sent so far, resent ones too, as UDP
payloads; the keyframes viewers asked for; and the packets resent.

## `spawn`

Runs a connection on a thread of its own until it ends, recording why.

## `ids`

The user and channel ids a stream key names, as numbers.

## `StreamSender`

Sends frames on a thread of its own; dropping it ends the connection.

## `StreamSender::start`

Connects to `server` and announces `width` by `height` video,
offering to send in `offers`, most wanted first. Discord picks the
first every viewer can decode; see [`Self::codec`].

## `StreamSender::sound`

Where the stream's sound goes.

## `StreamSender::send`

Queues a frame. A full queue drops it and asks for a keyframe, so
viewers recover once the network catches up.

## `StreamSender::resize`

Announces a new frame size with the next frame.

## `StreamSender::take_keyframe_request`

Whether the next frame should be a keyframe: at the start, after
dropped frames, or when a viewer asked for one.

## `StreamSender::target`

The bit/s to encode at: what keeps the uplink's queue short, within
Discord's cap and its server's estimate. See [`congestion`].

## `StreamSender::codec`

The codec Discord wants the frames in, once it said. It changes when
a viewer joins who can't decode it, or leaves; frames in another
codec are dropped.

## `StreamSender::sent`

What the stream sent so far, and what viewers asked of it.

## `StreamSender::withdraw`

Stops offering `codec`, which the encoder can't produce any more:
Discord then picks another, which [`Self::codec`] gives.

## `SentSoFar`

A stream's video sent since it started, as [`StreamSender::sent`] says:
bytes as UDP payloads, resent ones too; keyframes viewers asked for; and
packets resent when a viewer reported them lost.

## `StreamReceiver`

Receives someone's stream on a thread of its own; dropping it ends the
connection.

## `StreamReceiver::start`

Watches the stream, telling Discord the viewer decodes `decodes`,
most wanted first.

## `StreamReceiver::next`

The next whole frame, waiting at most `wait`.

## `StreamReceiver::take_sounds`

The stream's sound, decrypted Opus frames, for a player of its own.
It ends with the connection.

## `StreamReceiver::request_keyframe`

Asks the streamer for a keyframe, as after a frame that wouldn't decode.
