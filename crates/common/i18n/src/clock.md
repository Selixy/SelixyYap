# `clock.rs`

Message times and days in the local time zone and the chosen date format.

## `DateFormat`

How a date's day, month and year are ordered.

## `DateFormat::DayMonthYear`

`20/10/2026`, `20 October 2026`.

## `DateFormat::MonthDayYear`

`10/20/2026`, `October 20, 2026`.

## `DateFormat::YearMonthDay`

`2026-10-20`.

## `DateFormat::short`

The pattern a date in digits follows, such as `{day}/{month}/{year}`,
in the language: German writes `{day}.{month}.{year}`.

## `DateFormat::words`

The pattern a date in words follows, such as `{day} {month} {year}`.

## `DateFormat::numeric`

Discord's `<t:…>` timestamps in digits, in English.

## `DateFormat::long`

Discord's `<t:…>` timestamps in words, in English.

## `set_date_format`

Sets the date format for what follows; none follows the clock: 12-hour is
month first.

## `phrase`

A phrase of the catalog with its `{time}`, `{weekday}` and `{day}` filled in,
in `language`.

## `weekday_name`

A weekday's name in `language`.

## `month_name`

A month's name in `language`.

## `date_text`

A date in the pattern `dates` gives in the current language: in digits
(`20/10/2026`) or with the month named (`20 October 2026`).

## `now_ms`

Now, in Unix milliseconds.

## `render_timestamps`

`text` with Discord's `<t:…>` timestamps written as times; as it is
without Discord.

## `set_twelve_hour_clock`

Writes the `<t:…>` timestamps in Discord messages on a 12-hour clock from
now on, or a 24-hour one, as the app's setting says, and their dates in
the format [`set_date_format`] set.

## `time`

The clock time of a Unix time, such as `14:05`.

## `time_on`

The clock time of a Unix time on a 24-hour clock, such as `21:41`, or a 12-hour one,
such as `9:41 PM`.

## `time_with`

The same with its seconds, such as `21:41:05` or `9:41:05 PM`, when
`with_seconds`.

## `day`

The calendar date of a Unix time, such as `3 October 2026`; empty when unknown.

## `profile_day`

A profile's date as Discord's client writes it, such as `Nov 5, 2026`,
whatever the date format chosen; empty when unknown.

## `month`

A month as Discord's client writes when a server was made, such as
`Nov 2026`; empty when unknown.

## `calendar`

When a Unix time is from `now`, as Discord's client words an audit log
entry's: `Today at 21:41`, `Yesterday at …`, `Last Monday at …` within
the week before, `Tomorrow at …` or the weekday within the week after,
and its [`day`] beyond.

## `near_in`

[`calendar`]'s words within a week of `now`; none beyond.

## `event`

When a scheduled event runs, from `now`: its start as [`calendar`]
words it, but with the time on any day, such as `14 November 2026 at
21:00`, and its end after a dash, as a time on the same day or a
day and time on another.

## `sent`

When a message was sent, as Discord's client stamps it from `now`: its
time today, such as `21:41`, `Yesterday at …` or `Tomorrow at …`, and
the date before the time on other days, `20/10/2026 21:41` on a 24-hour
clock and `10/20/2026 9:41 PM` on a 12-hour one, as British and American
English write it, unless a date format is chosen.

## `lasted`

How long something that started at `started` has gone on at `now`, both
in Unix seconds, to the minute, as a busy voice channel's row shows it:
`<1m`, `42m`, `1h 05m`, `2d 3h`. A start after `now`, from a clock that's
a little behind Discord's, has only begun.

## `date`

The local calendar date of a Unix time, which [`day`] names; none when unknown.
