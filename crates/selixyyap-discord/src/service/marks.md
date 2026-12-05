# `marks.rs`

What a published snapshot marks on each server for this account (see
[`crate::marked`]), kept so unchanged servers and marks are shared.

## `Published`

A server as a snapshot published it: made from `source`, for an account
timed out there until `timeout`.

## `Published::listed`

`source`, or while a timeout lasts a copy of it that carries the
timeout, with its marks.

## `quiet`

Whether `channel` is a thread gone quiet at `now`, in Unix milliseconds.

## `ServerMarks::new`

What [`super::tracker::Tracker::snapshot`] marks on `server` for
this account, `me`, with `roles` there.

## `ServerMarks::unread`

These marks, made from `server`, with the unread state of its
channels and threads, and which threads are quiet, as they are at
`now`; none when that's all as it was, so nothing is copied.

## `settings`

The account's notification settings for `server`, the defaults until
Discord sends them.
