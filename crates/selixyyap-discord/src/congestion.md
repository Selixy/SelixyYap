# `congestion.rs`

How fast a Go Live stream sends: a sender-side controller that keeps the
uplink's queue short. Discord's client runs libwebrtc's delay-based
control on transport-wide feedback; SelixyYap reads the round trip and the
loss from the receiver reports Discord's stream server sends about the
video, which a queue at the sender's router lengthens too.

It starts below the cap, raises the target a little each report while
the round trip stays near the lowest seen, and lowers it below what the
server received when the round trip climbs well over that or packets are
lost, then holds. It doesn't rise far past what the encoder sends, so a
calm picture can't take it to a rate the uplink never carried, and near
the rate it last backed off from it rises slowly. The cap is Discord's
for the stream's height, or the server's estimate (REMB) when that's
lower.

## `FLOOR`

The lowest bit/s a stream is sent at, what Discord's client gives a
screen.

## `START`

The most a stream starts at, below the cap for 1080p, about what
Discord's client trials 1080p30 at for accounts without Nitro.

## `QUEUING`

A round trip this far over the lowest is a queue building.

## `QUEUING_REPORTS`

For this many reports in a row.

## `NEAR`

A round trip within this of the lowest leaves room to send more.

## `LOSSY`

Packets lost since the last report, out of 256, past which the target
drops: 10%, as libwebrtc's loss-based control.

## `SOME_LOSS`

And past which it doesn't rise: 2%.

## `BACK_OFF`

Each drop takes the target to this share, in hundredths, of what the
server received.

## `RAMP`

Each rise adds this share, in hundredths: about 17 s from the start to
1080p's cap, with a report a second.

## `NEAR_CAPACITY`

Near the rate it last backed off from, from this share of it in
hundredths, each rise adds a hundredth of that rate instead.

## `PAST_CAPACITY`

Past this share of that rate, in hundredths, the uplink carries more than
it did, and the target rises by [`RAMP`] again.

## `HEADROOM`

The target doesn't rise past this share of what was sent, in hundredths.

## `SENDING`

What was sent is measured over this long, in slices of [`SLICE`], so it
follows a picture that gets busy within a report or two.

## `RECEIVING`

What the server received is measured between reports at least this far
apart; Discord's come about two a second.

## `UNLIKELY`

A rate received past this many times the cap is a report that doesn't
add up, as after the sequence numbers restart.

## `HOLD`

After a drop, the target doesn't rise for this long.

## `BASELINE`

The lowest round trip is the lowest of those measured this long ago or
since, so a path that changes gets a new one.

## `start`

The bit/s a stream starts at under `cap`.

## `Reason`

Why the target changed, for the log.

## `Reason::Ramp`

The round trip stayed near the lowest.

## `Reason::Queuing`

The round trip climbed well over the lowest: a queue is building.

## `Reason::Loss`

Receiver reports said packets were lost.

## `Reason::Cap`

The cap or Discord's estimate fell below the target.

## `Slice`

What went out in [`SLICE`] from `at`.

## `Received`

Where a receiver report left the server's count of the video: when it
came, the highest sequence number received, extended, and the packets
lost so far.

## `Controller::cap`

Discord's cap for the stream's height.

## `Controller::estimate`

The server's estimate (REMB), once it sent one.

## `Controller::trips`

Round trips measured within [`BASELINE`], oldest first.

## `Controller::queuing`

Reports in a row whose round trip said a queue was building.

## `Controller::held`

Until when the target doesn't rise.

## `Controller::capacity`

The bit/s the server received when it last backed off, which is what
the uplink carried then, until the target rises well past it.

## `Controller::slices`

What went out within [`SENDING`], oldest first, video and resends,
and when the first packet did.

## `Controller::counted`

The report the bit/s received is measured from, and that bit/s.

## `Controller::sent`

Takes a packet of `bytes` sent `now`, video or a resend.

## `Controller::sending`

The bit/s sent over the last [`SENDING`], once the stream has sent
for that long.

## `Controller::packet_size`

The bytes of the packets sent lately, on average.

## `Controller::received`

The bit/s the server received between its last reports at least
[`RECEIVING`] apart.

## `Controller::target`

The bit/s to send at.

## `Controller::baseline`

The lowest round trip measured lately.

## `Controller::clamp`

Lowers the target to the limit when it's past it.

## `Controller::set_cap`

Takes a new cap, for a new frame size.
