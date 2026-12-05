# `upload_progress.rs`

How much of a message's files has gone up, told as Discord's client shows
it while it uploads.

## `UploadProgress`

Counts the bytes of every file of one message, and tells `report` the
total sent so far only when it moved by a whole percent and a quarter of a
second passed since the last report, and once when everything has gone. So
a large file is reported a few times a second at most, never per piece.

## `chunks`

A file's contents as the stream of 64 KiB pieces the upload sends, sharing
the file's buffer rather than copying it, each counted by `progress`.
