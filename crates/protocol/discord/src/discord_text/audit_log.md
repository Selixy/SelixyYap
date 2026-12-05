# `audit_log.rs`

A Discord server's audit log, as Audit Log in its settings fetches it:
`GET /guilds/{id}/audit-logs`, a page of entries and the names they
refer to, read into [`AuditLog`]. See "Audit Log" in docs/discord/server-settings.md.

## `command`

Fetches a page of the audit log, or gives back any other command.

## `page`

A page of the audit log, as `query` asks.

## `parse`

Discord's answer, with only what Audit Log reads.
