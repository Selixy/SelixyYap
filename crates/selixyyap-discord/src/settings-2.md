# `settings.rs` (2)

## `fixed64s`

The values of a repeated `fixed64` field: packed, or one by one.

## `status_field`

The settings' `status` as they hold it, its bytes, when they have one:
what a write of it starts from.

## `encode_status`

Base64 settings holding `status` alone, as a PATCH sends them: Discord
puts each top-level field it carries in place of the old one, and resets
what that field leaves out, so `status` always goes whole.

## `with_status_field`

`current`, the settings' `status`, with its field `number` set to
`value`, or left out with `None`, and the fields in `stale` taken out;
the rest as it was, unknown fields too, as Discord's client keeps them.

## `write_custom`

`current`, the settings' `status`, with the custom status set, or left
out to clear it with `None`, as Discord's client clears it. A new one
says when it was set, `now_ms`, as the client's does.

## `write_status`

`current`, the settings' `status`, with the status set: `online`,
`idle`, `dnd` or `invisible`. As in Discord's client it stays until
changed, the old one's end going with it, and says when it was set,
`now_ms`, or keeps when the same status was.

## `status_of`

The status `status`, the settings' field, holds, if any.

## `write_show_game`

`current`, the settings' `status`, sharing the game the account plays,
or not.

## `presence`

The presence a session sends the gateway, in IDENTIFY or opcode 3: the
status, and the custom status as an activity unless it has ended.
`away` marks the session AFK, so Discord sends this account's
notifications to its phone, and may show an online status as idle.

## `Away`

Nobody has used SelixyYap for a while: as the web client decides it, from
[`Away::after`].

## `Away::afk`

Away from the keyboard: Discord sends notifications to the phone.

## `Away::idle_since`

Shown idle since then, in Unix milliseconds.

## `IDLE_AFTER_MS`

The web client shows its account idle after 10 minutes without input.

## `AFK_TIMEOUT`

The AFK timeout the settings hold when they say none, in seconds.

## `Away::after`

How a session is away when nobody has used SelixyYap since
`inactive_since`, in Unix milliseconds: AFK after the account's AFK
timeout, at most 10 minutes, and idle after 10 minutes unless
`show_idle` is off. Also returns when that next changes.

## `fields`

A protobuf message's fields, as far as they parse.

## `put_field`

Writes a field as [`fields`] read it, to keep it as it was.

## `tests::status_only`

Settings holding a status written over none.
