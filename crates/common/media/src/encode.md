# `encode.rs`

Encoding for Go Live and the camera, through native/vp8.c with the libvpx
inside libwebrtc, native/h264.c with x264 (vendor/x264-src), and
native/hwenc.c with FFmpeg's hardware encoders (vendor/ffmpeg-src) where
the GPU has one. Frames arrive as RGBA or I420 and leave as VP8 frames,
H264 or H265 access units in Annex B form, or AV1 temporal units of OBUs
that give their sizes.

## `CLOCK`

RTP's video clock.

## `Effort`

How much work the H264 encoder puts into each frame: x264's superfast
preset, or its faster one, for a sharper picture at about twice the CPU.
VP8 takes no effort.

## `Encoder::engine`

Which encoder runs: "libvpx", "x264", or FFmpeg's name for a
hardware one, such as "h264_nvenc".

Which encoder runs: "libvpx", "x264", or FFmpeg's name for a
hardware one, such as "h264_nvenc".

## `Encoder::kbps`

The bitrate aimed for, in kbit/s.

## `Encoder::planes`

The frame as I420, for [`Self::encode`]: a full-size luma plane, then
two quarter-size chroma planes. Empty until it's first needed: the
screen and the camera arrive as I420.

## `Frame`

One encoded frame.

## `Opened`

An opened encoder's handle and functions, and its name.

## `Encoder::new`

An encoder for `width` by `height` frames, which must be even. With
`hardware`, H264 goes to the GPU's encoder where there is one, and to
x264 otherwise. H265 and AV1 have only the GPU's.

## `Encoder::replace`

Puts `opened` in place of the encoder running now.

## `Encoder::bitrate`

The bitrate aimed for, in kbit/s.

## `Encoder::set_bitrate`

Aims for `kbps` from the next frame on, without a keyframe.

## `Encoder::encode`

Encodes RGBA pixels of the encoder's size, shown at `pts` in
[`CLOCK`] units. None when the encoder skipped the frame.

## `Encoder::encode_i420`

Encodes an I420 picture of the encoder's size, like [`Self::encode`].

## `Encoder::encode_picture`

Encodes a camera's picture, at least the encoder's size: its top left
corner, when it's larger, as a picture an odd size loses a row or a
column.

## `Encoder::encode_planes`

Encodes three planes, each with its stride, into `out`: the encoded
size and whether it's a keyframe, or None when the frame was skipped.
When a hardware H264 encoder fails, x264 takes over from this frame,
with a keyframe; H265 and AV1 have nothing to take over.

## `open_software`

libvpx for VP8, x264 for H264.

## `open_hardware`

The GPU's encoder for `codec`, if it has one that opens.

SAFETY: plain values and a buffer of the size given, which the shim
ends with a zero.

## `tests::encode_four`

Four frames of moving colour, the third a forced keyframe, and the
engine that encoded them.

## `tests::check_h264`

Main profile H264 at `size` that decodes: parameter sets and an IDR
first, a forced IDR third. Returns the engine.

## `tests::encodes_h265_on_the_gpu`

H265 on the GPU, where it has an encoder for it: parameter sets and
an IDR first, a delta, then a forced IDR. SelixyYap can't decode H265,
so this reads the units' types.

## `tests::encodes_av1_on_the_gpu`

AV1 on the GPU, where it has an encoder for it: a sequence header
before the first frame and the forced keyframe, not the delta, and
OBUs that packetize whole.

## `tests::encodes_h264_on_the_gpu_or_falls_back`

The GPU's encoder where this machine has one, x264 where it hasn't:
the same stream either way.
