# `message.rs` (6)

## `render_timestamps`

`text` with each `<t:SECONDS>` or `<t:SECONDS:STYLE>` written as the
time it names, as [`Names::render`] writes them in messages; for text
that isn't rendered otherwise, such as a bio being written.

## `timestamp_tag`

A timestamp tag's inside, `SECONDS` or `SECONDS:STYLE`, as the time it
names; none for anything else, which Discord's client shows as written:
another style, or a time it can't place.

## `TimestampFormat`

How `<t:…>` timestamps write times and dates, as the app's settings
say: on a 12-hour clock or not, and a date's short and long forms, as
chrono formats such as `%d/%m/%Y` and `%-d %B %Y`.

## `TimestampFormat::DEFAULT`

Until the app says otherwise: day first, on a 24-hour clock.

## `set_timestamp_format`

Writes `<t:…>` timestamps in `format` from now on; the UI sets it at
start and when the clock or date format setting changes.

## `timestamp`

A `<t:SECONDS:STYLE>` timestamp in the local time zone, as Discord's
client shows each style, here with dates day first on a 24-hour clock:
`t` 14:05, `T` 14:05:09, `d` 06/10/2026, `D` 6 October 2026, `f` (and no
style) 6 October 2026 14:05, `F` Tuesday, 6 October 2026 14:05, `s`
06/10/2026 14:05, `S` 06/10/2026 14:05:09, `R` 3 hours ago. Messages
render once, so `R` says how long ago it was when the message arrived.

## `relative`

`seconds` from now in Discord's words: `in 5 minutes`, `2 days ago`.
Discord's client asks moment's `fromNow` with its thresholds for seconds
and minutes moved up, so minutes count to 59 and seconds don't show:
each unit is rounded, and the next one starts where that rounds to its
threshold.

## `date`

A day in Unix milliseconds as profiles show it, in the local time zone: `6 Oct 2026`.

## `Names::server_name`

The name the web client's poll voter list gives someone in a server (module 562153,
`useName`): their server nickname, then their display name. A nickname given to a friend only
counts in private conversations.
