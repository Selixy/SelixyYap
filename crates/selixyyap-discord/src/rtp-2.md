# `rtp.rs` (2)

## `Packet::orientation`

The video orientation it carries, if any.

## `parse`

Reads a decrypted RTP packet, skipping CSRCs, extensions and padding.

## `Assembled`

A whole received frame, as the sender encoded it.

## `MAX_FRAME`

The largest frame put together, far above a 4K keyframe.

## `Assembler`

Puts one SSRC's packets back together into frames. A frame missing a
packet is dropped, and frames are dropped until the next keyframe.

## `Assembler::obu`

AV1: the frame's latest OBU element, written once the next begins
or the frame ends, and whether it carries on in the next packet.

## `Pushed`

What a packet completed.

## `Pushed::lost`

A frame was lost, or none came yet to decode from, so the sender
should send a keyframe.

## `Assembler::wait_for_keyframe`

Drops frames until the next keyframe, as after one the decoder never
got.

## `Assembler::av1`

AV1's OBU elements, written as OBUs that give their size but for
the last, as DAVE left it: its decryptor reads the frame as the
sender sealed it. N in a packet's aggregation header makes the frame
a keyframe.

## `Assembler::write_obu`

Writes the OBU element held as an OBU, with its size or without.

## `Assembler::h265`

Writes NAL units in Annex B form with four-byte start codes, the form
DAVE expects.
RFC 7798: whole units, aggregation packets (48) and fragmentation
units (49). Random access units (types 16 to 21) make a keyframe.

## `picture_loss`

A picture loss indication from `sender` about `media`: RTCP asking for a keyframe.

## `sender_report`

An RTCP sender report from `ssrc`: that `timestamp` in the RTP clock
is `now` in wall-clock time, after `packets` packets carrying `octets`
bytes of payload. Receivers use it to place the stream in time.

## `rtp_clear_len`

The bytes authenticated but not encrypted at the start of an RTP packet:
the fixed header, CSRCs, and the extension preamble but not its body.

## `RTCP_CLEAR`

RTCP's clear part: its header and the sender's SSRC.

## `Transport`

Discord's transport encryption: the clear part is authenticated data,
the rest is encrypted, then the tag and a 32-bit counter, which is the
start of the nonce, follow.

## `Transport::MODES`

The modes SelixyYap asks for, best first.

## `Transport::seal`

Encrypts `packet` after its first `clear` bytes, in place.

## `Transport::open`

Decrypts a sealed packet, returning its clear part and plaintext.

## `wants_keyframe`

Whether a decrypted compound RTCP packet asks for a keyframe, with a
picture loss indication or a full intra request.

## `rtcp_kinds`

The packets in a decrypted compound RTCP packet, as `type/format` and
what each says, for the log: 200 is a sender report, 201 a receiver
report, 204 an application-defined packet, 206/1 a picture loss
indication and 206/15 a receiver's bitrate estimate (REMB).

## `remb`

A receiver's bitrate estimate (REMB) in one RTCP packet: the bit/s it
thinks the path carries, and the SSRCs that covers.

## `bandwidth_estimate`

The lowest bitrate a decrypted compound RTCP packet estimates for `ssrc`.

## `History`

The video packets sent lately, unencrypted, to resend when a viewer
reports one lost: about two seconds at 9 Mbit/s.

## `nacked`

The sequence numbers of `media` packets that generic NACKs (RTCP 205,
format 1) in a decrypted compound packet report lost: each entry names
one, and a bitmask the 16 after it.

## `is_rtcp`

Whether a datagram is RTCP rather than RTP, by its packet type.

## `nack`

A generic NACK (RTCP 205, format 1) from `sender` asking for `media`'s
packets `lost` again, in the order given: each entry names one, and a
bitmask the 16 after it.

## `Held`

A received video packet, kept until those before it arrive.

## `Held::unwrap_rtx`

The packet a retransmission on `media`'s RTX SSRC carries (RFC 4588):
its sequence number, then its payload. None for padding, which a
server sends there to probe the path.

## `GIVE_UP`

How long a missing packet is waited for, how often it's asked for again,
and how many times, before the frames after it go to the assembler
without it. Discord's servers are a few tens of milliseconds away.

## `HELD`

Packets held at most while one is missing, about a second at 9 Mbit/s.

## `MAX_MISSING`

Missing packets waited for at most, and asked for at once: a sender
skipping far ahead again and again would otherwise run up thousands, and
a request too large to send.

## `Reorder`

Puts one SSRC's packets back in sequence for the assembler, as they can
arrive out of order, and asks for missing ones again (NACK), as Discord's
client does, rather than losing every frame until the next keyframe.

## `Reorder::next`

The extended sequence number of the next packet to hand on.

## `Reorder::first`

For receiver reports: the first extended sequence number, and the
packets received since.

## `Arrival`

What a packet was to the reorder buffer.

## `Arrival::Recovered`

One it was waiting for, probably resent.

## `Arrival::Late`

A duplicate, or too late: the packets after it went on without it.

## `Reorder::extend`

`sequence` extended to 64 bits, nearest the highest seen so far.
