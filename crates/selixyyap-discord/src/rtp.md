# `rtp.rs`

RTP for Go Live video: packetizing and reassembling VP8 (RFC 7741),
H264 (RFC 6184), H265 (RFC 7798) and AV1 (AOM's RTP payload format)
frames, Discord's "rtpsize" transport encryption, and the
RTCP that goes with them.

## `OPUS`

The payload types SelixyYap offers Discord, as Discord's clients number them.

## `Codec`

The video codecs SelixyYap sends or receives.

## `Codec::from_name`

As Discord names it in session descriptions.

## `Codec::payload_types`

The payload types of the codec and of its retransmissions.

## `CHUNK`

Frame bytes per packet, leaving room for headers, the tag and the nonce
within a typical path MTU.

## `HEADER`

RTP's fixed header.

## `STREAM_RID`

The stream id op 12 declares a stream under. Each video packet names it
in an extension, which is how Discord ties the packet to the stream.

## `TRANSPORT_SEQUENCE`

One-byte extension ids in the numbering a Discord client sends with,
which isn't the numbering in Discord's WebRTC SDP: there id 5 is playout
delay, here it's the transport-wide sequence number, and a packet with a
malformed one is dropped. Discord's own clients also send a playout
delay of 0/0 as id 6; from SelixyYap, Discord's iOS app shows that stream
black, so SelixyYap leaves it out.

## `REPAIRED_RID`

The stream id on a retransmission, in place of [`RID`].

## `VIDEO_ORIENTATION`

`urn:3gpp:video-orientation` (CVO), which Discord's native clients
number 4 (docs.discord.food, Voice Connections, "Native RTP Header
Extensions"; its WebRTC SDP says 13). Phones film in the sensor's
orientation and say here how to turn each frame upright.

## `EXTENSIONS`

The extension block's size: its preamble, then three words of elements.

## `opus_packet`

An RTP packet carrying one Opus frame from `ssrc`, with `timestamp` in
48 kHz samples and no extensions, as a call's audio goes. The marker
starts a burst of sound.

## `Packetizer`

Cuts encoded frames into RTP packets for one SSRC.

Version 2 with the extension bit.

Screen content.

## `Packetizer::rtx_sequence`

Retransmissions' own numbering, on the RTX SSRC.

## `Packetizer::transport`

Counts every packet sent, for Discord's congestion control.

## `Packetizer::set_codec`

Packetizes frames in `codec` from the next one, keeping the numbering.

## `Packetizer::packets`

The packets carrying `frame`, unencrypted, with `timestamp` in the
90 kHz clock. The last one has the marker bit. AV1 marks a keyframe
in its first packet; the other codecs' payloads show it themselves.

## `Packetizer::retransmit`

A packet sent before, again: on `rtx_ssrc` with the RTX payload type
and numbering, the original sequence number before its payload
(RFC 4588), and the repaired stream id. None for a packet that isn't
this packetizer's video.

## `Packetizer::header`

An RTP packet with the extensions a Discord client sends, naming
the stream with `rid`, and the next transport sequence number.

## `Packetizer::vp8_payloads`

VP8 payloads: each chunk after the extended payload descriptor with
a 15-bit picture id; S marks the start of the frame's first partition.

## `h264_payloads`

H264 payloads in packetization mode 1: a NAL unit that fits goes whole,
a bigger one in fragmentation units (FU-A).

The indicator keeps the unit's F and NRI bits; the FU header
its type, with start and end flags.

## `h265_payloads`

RFC 7798's payloads for an H265 access unit: each NAL unit whole when it
fits, and a larger one as fragmentation units (type 49), whose payload
header keeps the unit's F bit, layer and temporal id, and whose FU header
carries its type with start and end flags.

## `OBU_SEQUENCE_HEADER`

AV1 OBU types the packetizer and DAVE handle apart.

## `OBU_EXTENSION`

An OBU header's extension and size flags.

## `obu_elements`

The OBUs of an AV1 temporal unit, each as an OBU element: its header
(and extension) without the size flag, then its payload. As libwebrtc's
packetizer reads them: an OBU without a size runs to the end of the
frame, as DAVE leaves the last one with its trailer after it; temporal
delimiters, tile lists and padding are dropped. None when an OBU runs
past the frame, or sets a bit its header keeps clear.

The forbidden bit and the reserved one.

The extension's reserved bits, after the temporal and spatial ids.

## `av1_payloads`

AV1 payloads as AOM's RTP payload format lays them out: an aggregation
header, then OBU elements, each after its LEB128 length but for the last
when the packet holds three or fewer (W). An element too large for a
packet carries on in the next: Y marks the packet it continues from, Z
the one it continues in. N marks a keyframe's first packet when it
starts with the sequence header, as libwebrtc's packetizer marks it, and
receivers take a frame starting so for a keyframe. OBUs of different
temporal or spatial layers never share a packet. A malformed frame gives
no packets.

## `read_leb128`

An unsigned LEB128 number and the bytes it took: at most eight, as AV1
allows.

## `nal_units`

The NAL units of an Annex B access unit, without their start codes. As
libwebrtc finds them: a start code is 0 0 1, with at most one more zero
before it, so bytes of a unit that happen to be zero stay in it.

## `Orientation`

How to turn a camera's frame to show it upright, from the sender's
video orientation (3GPP TS 26.114, 7.4.5): a byte `0000CFRR`, the
quarter turns clockwise in `RR` and a left-right flip in `F`. The camera
bit `C` (front or back) changes nothing shown. libwebrtc, which Discord's
apps are built on, sends it on a frame's last packet whenever it isn't
upright, and once more when it turns back.

## `Orientation::turns`

Quarter turns clockwise, 0 to 3.

## `Orientation::flip`

Flipped left to right, after turning.

## `orientation`

The video orientation among a packet's header extensions, `profile`
being the extension block's first word: one-byte elements (`0xBEDE`,
RFC 8285), as Discord sends, or two-byte ones (`0x100x`).

## `Packet`

A decrypted RTP packet.
