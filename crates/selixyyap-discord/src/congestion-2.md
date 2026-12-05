# `congestion.rs` (2)

## `Controller::set_estimate`

Takes the server's bandwidth estimate (REMB).

## `Controller::count_received`

Counts the packets the server received since the report it counts
from, as the highest sequence number grew less the packets lost
meanwhile, at the size of those sent lately.

The count of packets lost is 24 bits, and signed: duplicates can
take it down.

## `Controller::report`

Takes a receiver report about the video, received `now`: the round
trip it measured, if it echoed a sender report this end still
knows, and what it says the server received and lost.

## `Controller`

Below what the uplink carried, which is what the server got
while the queue built, however much more went out: a picture
that turned busy at once sends far past it.

Rising only on a round trip measured: without one, sending more
could fill the queue unseen.

Only a rate the encoder came near was tried on the uplink.

## `tests::PACKET`

The bytes of each packet the tests send.

## `tests::Uplink`

A stream on an uplink: what it sends, what the server gets of it,
and the reports the server sends back.

## `tests::Uplink::owed`

Bytes owed to the next packet, so a rate that isn't a whole
number of packets a step still adds up.

## `tests::Uplink::highest`

The server's count: the highest sequence number and packets
lost so far.

## `tests::Uplink::send`

Sends `bits` a second for `time`, in 10 ms steps, of which the
server gets `carried` a second; the rest is still queued.

## `tests::Uplink::report`

The report the server sends, with `trip` and `lost` packets out
of 256 lost since the last.

## `tests::Uplink::seconds`

Seconds of sending `bits` a second, all carried, each followed
by a report with `trip` and `lost`.

## `tests::Uplink::busy`

Seconds of sending at the target, as a busy picture does.

## `tests::near`

Whether `rate` is within a hundredth of `wanted`, as packets of
[`PACKET`] measure it.

## `tests::does_not_rise_far_past_what_is_sent`

Busy again, it rises as the encoder follows.

## `tests::backs_off_to_what_the_uplink_carried_after_a_jump`

A calm picture, then a busy one at once, on an uplink that carries
less than when the target was reached: one back-off takes it below
what the uplink carries, however far past it the jump sent.
