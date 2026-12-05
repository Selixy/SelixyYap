# `video.rs`

Video files, through native/video.c: MP4, MOV and WebM, with H264, VP8,
VP9 or AV1 pictures and AAC, Opus, MP3, Vorbis or FLAC sound. Tenor and
Giphy GIFs reach Discord as MP4s, which SelixyYap decodes into an animation as
it does a GIF's frames; [`crate::video_player`] plays the rest.

## `SEEK_SIZE`

FFmpeg's `AVSEEK_SIZE`: asks for the file's size rather than moving.

## `SOUND_ONLY`

video.c's `SOUND_ONLY`: a file's sound, without pictures.

## `ANIMATION_MS`

How much of a video becomes an animation; the rest is left out.

## `ANIMATION_FRAMES`

The most pictures such an animation keeps: a minute at 60 a second.

## `is_video`

Whether the bytes start as a video file does: an MP4 or MOV's `ftyp`
box, or WebM's EBML header.

## `Source`

Where a video file is read from: memory, or a file still downloading.

## `Source::size`

The file's whole size, once it's known.

## `Sound`

Decoded sound: interleaved samples, one a channel.

## `Next`

What [`Video::decode`] decoded.

## `Next::Picture`

A picture, which [`Video::picture`] writes out, showing at this time
in milliseconds, when the file says.

## `Next::Sound`

Sound, which [`Video::sound`] gives, starting at this time.

## `Video`

A video file being decoded.

## `Video::_source`

Boxed twice so FFmpeg holds a thin pointer that stays put.

## `Video::duration_ms`

How long it plays, when the file says.

## `Video::sound`

Its sound's sample rate and channels, when it has sound and SelixyYap was
asked for it.

The sound [`Self::decode`] gave last. Its rate and channels can
differ from what the file said when it opened.

## `Video::open`

Opens the file's first video, when it has one SelixyYap can decode, and
with `sound`, its sound.

## `Video::open_sound`

Opens only the sound of a file, which needn't have pictures, such as
an MP3 or an Ogg file; [`Self::decode_sound`] decodes it.

## `Video::open_with`

As [`Self::open`], decoding on up to `threads` threads.

## `Video::open_as`

Opens what `sound` asks for, as video.c's `selixyyap_video_open` takes it.

## `Video::decode`

Decodes up to the next picture or sound, in the order the file has them.

## `Video::decode_sound`

Decodes up to the next sound, reading past pictures and keeping them
for [`Self::decode`]: in a file, sound can trail the pictures it plays
with by a second. None at the end of the sound, or when no more
pictures can be kept.

## `Video::picture`

Writes the picture [`Self::decode`] gave last into `rgba` at `width` by
`height`.

## `Video::seek`

Moves to the last keyframe at or before `time_ms`; what comes before
that time is for the caller to skip.

## `decode_animation`

A video as an animation that fits `width` by `height`, as a GIF is:
silent, looping, at most a minute of it. Each picture shows until the
next one's time, and the last until the video's end, as a GIF's often
lingers; any without a time, and a last the file gives no end, as long as
the one before. A video that fails partway shows what came before.

## `Shown`

A video animation's first picture, its size and each picture's delay, as
the decoding worker sends them back.

## `Shown::picture`

The animation as a picture, reading the frames from `kept` when it's
`data`'s file, rather than from a copy of `data`.

## `first_picture`

What [`decode_animation`] decodes, before it becomes a picture.

## `decode_sound`

A sound file as 48 kHz stereo samples, `longest_seconds` at most.

## `frames`

A video animation's pictures from the first, at `width` by `height`, each
decoded as it's taken, 3600 at most. One thread decodes them: they're small, and come
one at a time.

## `tests::timeline`

Each picture's and sound's time, to the end, and how many samples
of each channel the sound held.
