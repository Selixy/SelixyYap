# `layout_file.rs`

The data folder's `layout.json`, where the window keeps its
arrangement and the settings that are the window's own.

## `LAYOUT`

The file, in the data folder.

## `write`

Writes `bytes` as `root`'s `layout.json`: to a file beside it, then over
it, so a crash or a power cut mid-write leaves the old file whole
rather than a short one that reads as empty. The folder is `0700` and the
file `0600` ([`private`]).
