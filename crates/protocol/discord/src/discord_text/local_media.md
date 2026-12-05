# `local_media.rs`

What a message being sent shows of its pictures and videos before Discord
has them: the picture read from the file on disk, at the size the message
shows it.

## `Media`

A file the message shows as a picture or as a video, rather than as a file
card.

## `Shown`

A file's own size and its picture, fit to `PREVIEW_WIDTH` by
`PREVIEW_HEIGHT`.

## `Handover`

The pictures of messages Discord has confirmed, by nonce, kept until
Discord's own previews have arrived so the message doesn't blink.

## `media`

Whether a file name is a PNG, JPEG, WebP, GIF, MP4, MOV or WebM.

## `dimensions`

A picture's size, read from its header alone; a video's comes with its
first picture.

## `preview`

Decodes a file's picture at preview size: a GIF or WebP keeps its
animation, read from the file; a video gives its first picture.
