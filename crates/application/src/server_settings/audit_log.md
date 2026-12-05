# `audit_log.rs`

Audit Log, as Discord's server settings show it: who did what, newest
first, with the lines each row's arrow opens. Each page Discord sends is
put into Discord's sentences once, as it arrives, and only those are
kept. The templates are Discord's own, from its web client; see "Audit
Log" in docs/discord/server-settings.md.

## `AUDIT_PAGE`

How many entries Discord sends at a time; a page this long may have
older ones.

## `GROUP_SECONDS`

Entries within this many seconds of the first, by the same moderator to
the same thing, show as one row, as in Discord's client.

## `GROUP_MOST`

The most entries a row takes in.

## `DISCORD_EPOCH`

Discord's epoch, in Unix milliseconds, from which snowflakes count.

## `AUDIT_ACTIONS`

Discord's "Filter by Action", in its order: each action's number and
name.

## `PERMISSION_NAMES`

The permissions a change grants or denies, by bit, in the order and
with the names Discord's log lists them.

## `Span`

A piece of a sentence: plain, in bold, or a time in bold, which the
screen words as "Today at 16:20".

## `Span::Time`

Unix seconds.

## `BOLD`

Marks bold in [`Words`], and a time's start and end.

## `Words`

A sentence of Audit Log's, held as one string: a row holds only this,
not a string for each of its pieces.

## `Words::spans`

The sentence's pieces, in order.

## `Piece`

A piece of a sentence as it's made.

## `AuditKind`

Whether an action made, changed or removed something, which colours
its lines' numbers.

## `AuditLine`

A line a row's arrow opens, and the items under it, such as the
permissions a role was granted.

## `AuditRow`

A row of Audit Log: an entry, or several close together.

## `AuditRow::id`

Its oldest entry's id, from which an older page starts.

## `AuditRow::actor`

Who did it, in [`AuditLogPage::actors`]; none for AutoMod, or
someone Discord didn't name.

## `AuditRow::start`

When its first and last entries were, in Unix seconds.

## `AuditInput`

Something done on Audit Log.

## `AuditInput::User`

Shows only what a user did, by id, or everyone's.

## `AuditInput::Action`

Shows only an action, by its number, or all.

## `AuditInput::More`

Fetches older entries.

## `AuditInput::Toggle`

Opens a row's lines, by its place in the list, or closes them.

## `AuditLogPage`

Audit Log, as fetched so far.

## `AuditLogPage::older`

Discord may have older entries.

## `AuditLogPage::asking`

What Discord is asked for.

## `AuditLogPage::actors`

Who the fetched entries name as having done something, for the
user filter, by id.

## `AuditLogPage::open`

The row whose lines show, by its place in the list.

## `AuditLogPage::failed`

Discord didn't send the newest entries.

## `AuditLogPage::deleted`

The names of things the fetched entries deleted, by id.

## `AuditLogPage::fetching`

Waiting for Discord.

## `AuditLogPage::take`

Discord sent `log`, for `query`: the first page, or older entries.

## `AuditLogPage::filter`

What to ask Discord for to show `user`'s and `action`'s entries
from the newest, or `None` while it's busy, as Discord's client
ignores a filter then.

## `AuditLogPage::more`

What to ask Discord for to show older entries.

## `AuditLogPage::toggle`

Opens a row's lines, or closes them if they're open; one row's
show at a time.

## `AuditLogPage::refused`

Discord didn't send what was asked.

## `Known`

What the open server knows, for naming the channels, roles and emoji
entries refer to.

## `Known::channel`

A channel as Discord's log names it: `#name` for one that holds
messages, `name` for a voice channel, category or thread.

## `Known::guild_id`

The server's id, as Discord has it.

## `Group`

Entries shown as one row: the oldest, when the newest was, and all
their changes, oldest first, each entry's reason before its changes.

## `seconds`

When a snowflake was made, in Unix seconds.

## `group`

Puts a page's entries, newest first, into rows, oldest first, as
Discord's client groups them.

## `groupable`

Whether entries of an action may share a row.
