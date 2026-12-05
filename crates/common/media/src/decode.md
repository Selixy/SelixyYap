# `decode.rs`

Decoding a watched Go Live stream: VP8 with libvpx and H264 with FFmpeg,
both inside libwebrtc, through native/decode.c; AV1 with libwebrtc's
dav1d, through native/av1.c; and H265 with the HEVC decoder of
vendor/ffmpeg-src's FFmpeg, through native/hevc.c, where it's built.

## `DECODES`

The codecs a viewer tells Discord it decodes, most wanted first: AV1
everywhere, H265 only where FFmpeg's HEVC decoder is built in, on Linux
and Windows.

## `Picture`

A decoded picture, valid until the decoder's next frame.

## `Decoder::new`

A decoder on up to four threads, for a stream shown large.

## `Decoder::with_threads`

A decoder on `threads` threads; each keeps frames of its own.

## `Decoder::decode`

Decodes a whole frame. None while the decoder holds it back.

SAFETY: the frame outlives the call; the picture points into the
decoder, which `Picture` borrows.

## `Picture::i420`

The picture's planes, as a feed's sink takes them.

## `Picture::to_rgba`

Writes the picture as RGBA, `width * 4` bytes a row.

## `tests::first_unit`

The first access unit of an Annex B recording: up to its second
delimiter, whose NAL header starts with `delimiter`.

## `tests::first_temporal_unit`

The first temporal unit of an AV1 recording: its OBUs, each giving
its size, up to the second temporal delimiter (type 2).
