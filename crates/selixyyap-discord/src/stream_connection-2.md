# `stream_connection.rs` (2)

## `Role`

Which way the video goes.

## `send_codecs`

Connects to a stream's server: identifying with its RTC server and a
screen, and offering the codecs `role` needs.
Select protocol's codecs for a sender: Opus, then each of `offers` by
priority, and `withdrawn` ones it can't encode any more. A sender
decodes nothing of its own stream.

## `receive_codecs`

Select protocol's codecs for a viewer: Opus, then each of `decodes` by
priority, to decode only.

## `codecs`

Opus, then each video codec with whether it's encoded and decoded, most
wanted first.

## `if op == 11 {`

Tell whoever connected about the video again, in case
the server doesn't pass it on to late viewers.

## `retarget`

Hands the encoder the controller's new target, and logs why it changed,
with what the receiver report that changed it said: the round trip it
measured, and the packets lost out of 256.

## `Sent`

What a streamer sent and heard back since it last logged.

## `Sent::sounds`

Opus frames of the stream's sound.

## `Sent::rtcp`

RTCP by packet type and feedback format, as `type/format`.

## `Sent::said`

What the last of each kind said.

## `Sent::requests`

Keyframe requests among them.

## `Sent::resent`

Packets resent when a viewer reported them lost, and those already
gone from the history.

## `Sent::unopened`

RTCP that wouldn't decrypt.

## `Sent::rtp_back`

RTP, which a streamer isn't sent.

## `Sent::round_trip_ms`

The last round trip a receiver report measured.

## `Streamer`

What the server said about the streamer's video.

## `Streamer::codec`

The codec of a packet, by its payload type or, from the streamer's
video SSRC, by what Discord chose.

## `Received`

What a viewer's connection has received, logged while no picture
reaches the decoder so a stuck stream shows where it stops.

## `Received::other`

Packets of a payload type that isn't the streamer's video.

## `Received::sounds`

Opus frames of the stream's sound, and those that wouldn't decrypt.

## `Received::resent`

Packets on the RTX SSRC: resent video, and padding.

## `Received::reordered`

Video packets that came out of order, those that came after they
were asked for again, those that came too late or twice, and those
never seen.

## `Received::asked`

Packets asked for again (NACK), and keyframes asked for (PLI).

## `Received::behind`

Frames dropped because the decoder was behind.

## `Video`

One SSRC's video on its way to frames.

## `Video::reported`

For receiver reports: the counts at the last one.

## `Some`

A full queue drops sound the player can't keep up with.

## `if incoming.len() >= MAX_SSRCS && !incoming.contains_key(&he`

Packets can name any SSRC: past a few, a new one isn't
given buffers of its own.

## `received.behind += 1;`

The decoder is behind; the frames after this one
need it, so wait for a keyframe.

## `if (lost || shared.keyframe.load(Ordering::Relaxed))`

Ask for a keyframe after a loss, or when the decoder asked.

## `tests::paces_frames_by_the_target`

A 40 kB frame at 4 Mbit/s goes out at 10 Mbit/s, in 32 ms.

A 200 kB keyframe goes out within two frames, 67 ms at 30 fps,
not 160 ms at 2.5 times the target.

## `tests::schedules_a_frame_past_its_burst`

Ten packets of 1000 bytes at 8 Mbit/s: a millisecond each past
the first eight, which go at once.
