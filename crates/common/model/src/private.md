# `private.rs`

SelixyYap's data folder and files, readable by the person alone: the
folder in `0700` and its files in `0600` on Unix, even when an older
version left them open to others.

## `folder`

Makes a folder and those above it that are missing, `0700`, and sets an
existing one back to `0700`.

## `write`

Replaces a file's bytes, the file being `0600` before anything is written
to it.

## `only_mine`

Sets a path's Unix mode; nothing elsewhere.
