# `chat.rs` (19)

## `ServerSettingsPage::Invites`

The server's invites, and its settings, which say whether invites
are paused.

## `ServerSettingsPage::Emoji`

The server's emoji or stickers, and its settings, which give its
slots.

## `AuditLog`

A page of a Discord server's audit log, as Discord sends it: its
entries, newest first, and the names they refer to.

## `AuditLog::users`

The users the entries name, by id.

## `AuditLog::names`

The names of the webhooks, integrations, threads, events, AutoMod
rules and app commands the entries name, by id.

## `AuditEntry`

Something done in a Discord server, as its audit log records it.

## `AuditEntry::id`

A snowflake, which holds when.

## `AuditEntry::action`

Discord's `action_type`, such as 20 for a kick.

## `AuditEntry::user`

Who did it, by user id.

## `AuditEntry::options`

What Discord adds for some actions, such as a count or a channel.

## `AuditChange`

A field an entry changed, from and to.

## `AuditUser`

A user an audit log names: their username, as Discord's log shows it,
and their avatar's address.

## `AuditQuery`

Which audit log entries to fetch: before an entry's id, by a user, of
an action.

## `Ban`

Someone banned from a Discord server, as Bans lists them: their name,
and their username under it once they have a display name.

## `Ban::reason`

Why, as the moderator gave it; none from a ban made while Bans was
open, as in Discord's client.

## `ServerRoles`

What Roles shows: a server's roles and what they may have.

## `ServerRoles::roles`

Highest first, @everyone last.

## `ServerRoles::role_icons`

The server's boost level or features give roles icons
(`ROLE_ICONS`).

## `ServerRoles::community`

A Community server, whose roles have Stage and Insights permissions.

## `ServerRoles::open`

A role to open, which the action that sent these just made.

## `RoleDetail`

A role of a Discord server in full, as Roles shows it.

## `RoleDetail::position`

Higher roles list first; @everyone is 0.

## `RoleDetail::color`

Its colour, 0 for none, and a gradient's others, which SelixyYap
keeps as they are.

## `RoleDetail::hoist`

Listed apart from online members.

## `RoleDetail::managed`

What gives it, when not people.

## `RoleDetail::icon`

Its icon's address, or a Unicode emoji in its place.

## `RoleDetail::members`

How many members hold it.

## `RoleManager`

What gives a role, when people don't.

## `RoleChange`

A role as saving it sends it: every field, as Discord's client sends
them, and its icon only when it changes.

## `RoleChange::icon`

A new icon, or `None` to remove it, which removes the emoji too.

## `ChannelOverwrite`

A Discord channel's or category's change to what a role or member may
do there: the bits it allows and those it denies, over the server's.

## `ChannelOverwrite::id`

The role's id, the server's for @everyone, or the member's user id.

## `OverwriteChange`

What Channel Permissions has Discord do with a channel's overwrites.

## `OverwriteChange::Put`

Set these, one at a time: a save, or a role or member added.

## `OverwriteChange::Delete`

Take a role's or member's off.

## `OverwriteChange::Sync`

Replace them all with these, the category's, as Sync Now does.

## `ListedMember`

A member as Members lists them.

## `ListedMember::person`

Their name here, username and avatar.

## `ListedMember::joined`

When they joined the server, in Unix milliseconds.

## `ListedMember::timed_out_until`

Until when they're timed out, in Unix milliseconds; 0 for not.

## `ListedMember::unusual_dms`

Discord's safety signals: unusual DMs lately, an account it
suspects of spam, a name AutoMod quarantined.

## `ListedMember::bot`

A bot, which can't be given the server.

## `JoinMethod`

How a member joined a server, as Members' Join Method shows it.

## `JoinMethod::Integration`

An integration, such as `twitch` or `youtube`.

## `JoinMethod::Invite`

An invite's code.

## `JoinMethod::Manual`

Manual verification, with the invite's code if any.
