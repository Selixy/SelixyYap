# `rtp.rs` (3)

## `Reorder::ready`

The packets ready in sequence, and how many were given up on.

## `Reorder::to_ask`

The missing packets to ask for now: newly missed ones, and those
still missing a while after the last ask.

## `Reorder::counts`

The highest extended sequence number received, and the packets
expected so far that never came, for a receiver report.

## `receiver_report`

An RTCP receiver report from `sender` about `media`: the highest
sequence number received, extended, packets lost, the fraction lost
since the last report (out of 256), and the last sender report heard
(the middle of its NTP time) with the delay since, in 1/65536 s.

## `report_blocks`

The report blocks of the sender and receiver reports in a decrypted
compound RTCP packet: each about one SSRC, with the packets lost from it
so far and the highest sequence number received, extended.

## `Reception`

What one report block of a sender or receiver report says about an SSRC.

## `Reception::fraction_lost`

Packets lost since the previous report, out of 256.

## `Reception::lost`

Packets lost so far.

## `Reception::highest`

The highest sequence number received, extended.

## `Reception::jitter`

Interarrival jitter, in the stream's RTP clock.

## `Reception::last_report`

The middle 32 bits of the NTP time of the last sender report heard
from the SSRC, or 0 before one, and the delay since it, in 1/65536 s.

## `reception`

The last report block about `ssrc` in a decrypted compound RTCP packet.

## `round_trip`

The round trip a report block measured: from `sent`, when this end sent
the sender report it echoes, to `received`, less the `delay` the other
end held it, in 1/65536 s. None when the delay is longer than the time
between, as a report about another sender report would be.

## `sender_reports`

The sender reports in a decrypted compound RTCP packet: each sender's
SSRC and the middle 32 bits of its NTP time, which a receiver report
echoes.

## `tests::drops_an_av1_element_that_never_ends`

An AV1 element that carries on in every packet, never reaching the
frame, is held to the same limit.

## `tests::extended`

A packet with header extensions `profile` and `elements`, padded to
whole words, around a one-byte payload.

## `tests::obu`

An OBU of `kind` that gives its size.

## `tests::av1_recording`

libaom's AV1 of the H264 recording, cut into temporal units at their
delimiters.

## `tests::packetizes_av1_as_dave_leaves_it`

A frame as DAVE leaves it: its last OBU without a size, running into
DAVE's trailer, which goes out with it; and an element across three
packets, then more than three in one packet.

## `tests::sends_nothing_of_a_malformed_av1_frame`

the forbidden bit

a size flag without its size

a size that never ends

a payload past the frame

an extension flag without the extension

the extension's reserved bits

## `tests::keeps_av1_layers_apart`

OBUs whose extensions name different temporal or spatial layers go
in packets of their own; those without one go along with either.
