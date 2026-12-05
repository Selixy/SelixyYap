# `call_video.rs`

A call's camera video: this account's camera out, announced with op 12,
and everyone else's in, as op 15 asks for it. Sending and receiving work
as a Go Live stream's do (`stream_connection.rs`): the same packetizing,
resending on NACK, reassembly and keyframe requests, and DAVE.

## `KEYFRAME_REQUESTS`

How often a receiver may ask a sender for a keyframe.

## `SENDER_REPORTS`

How often a sender sends an RTCP sender report.

## `RESENDS`

The most packets resent for one NACK.

## `Camera`

The camera's frames on their way to the call, and what the call asks of
the encoder.

## `CameraSender`

Where the encoder sends the camera's frames.

## `CameraSender::send`

Queues a frame. A full queue drops it and asks for a keyframe.

## `CameraSender::take_keyframe_request`

Whether the next frame should be a keyframe: at the start, after a
dropped frame, or when someone watching asked.

## `camera`

A camera's frames from the encoder to the call: `width` by `height` at
`fps`, in [`SEND_CODEC`].

## `VideoFrame`

Someone else's camera, whole frames as they sent them.

## `VideoFrame::orientation`

How to turn it upright, as the sender last said.

## `Sending`

This account's camera, sending.

## `Sending::announce`

Announces the camera with op 12, as on a new connection.

## `Sending::next`

The camera's next frame, waiting for it.

## `Sending::feedback`

Answers RTCP about the camera: resends what was lost, and passes a
keyframe request to the encoder.

## `Sending::clear`

Tells the call the camera stopped: no video SSRC, and no streams.

## `Incoming`

One person's camera on its way to whole frames.

## `Incoming::orientation`

The orientation the sender last gave, which holds until it gives
another: libwebrtc leaves it out of upright frames' packets.

## `Receiving`

Everyone else's cameras: who films on which SSRC, what SelixyYap asked for,
and the frames on their way.

## `Receiving::incoming`

By video SSRC.

## `Receiving::wants`

The quality asked for each person's camera, 0 to 100, and the
pixels it shows at.

## `Receiving::reset`

A new connection: SSRCs start over, and are announced again.

## `Receiving::learn`

Learns who films on which SSRC from op 12; a zero video SSRC means
their camera stopped. Says whether op 15 should be sent again.

## `Receiving::want`

Sets the quality asked for each person's camera; those left out get
none.

## `Receiving::ask`

Asks the server for the cameras wanted, at their quality, and none
of the others (op 15). Everything else, everyone's sound above all,
is wanted in full: `any` covers every stream left unnamed, and 0
stops one.

## `Receiving::receive`

Takes a received video packet, if it's a camera's.

## `Receiving::repair`

Puts frames together from what arrived, hands them on, and asks
again for what's missing.
