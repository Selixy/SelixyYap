# `api.rs` (4)

## `Api::note`

This account's note on `user`; empty when it has none.

## `Api::set_note`

Sets this account's note on `user`, or removes it with an empty one.

## `Api::close_dm`

Closes a DM, which leaves the DM list until either side writes again.

## `Api::leave_group`

Leaves a group DM; with `silent`, as its dialog's "Leave without
notifying other members" does, Discord posts no message that this
account left. Discord's client sends `silent` either way.

## `Api::guild_settings`

Changes this account's notification settings for a server, or with
[`crate::ready::PRIVATE`] its DMs, by `body`, a partial settings
object; see [`crate::notifications::Change::body`]. Discord answers
with USER_GUILD_SETTINGS_UPDATE too.

## `Api::guilds_settings`

Changes this account's settings for one or more servers, never its
DMs, by `body`, `{"guilds": {"<id>": <partial settings>}}`, as
Discord's client does; see [`crate::notifications::flags_body`].
Discord answers with USER_GUILD_SETTINGS_UPDATE for each server.

## `Api::set_member_nick`

Sets the nickname of `user` in a server, or with none this account's
own, which takes Change Nickname rather than Manage Nicknames; empty
resets it.

## `Api::modify_member_me`

Changes this account's member object in a server: its nickname and
server avatar, as Discord's per-server profile editor sends them.
Discord answers with the member, and GUILD_MEMBER_UPDATE.

## `Api::modify_guild_profile`

Changes this account's profile in a server: its banner, bio and
pronouns. Discord answers with the profile, and no gateway event.

## `Api::finish_mfa`

Turns a confirmation into the token a request held back for
two-factor authentication goes again with: `data` is the code, the
password or the backup code, by `method`.

## `Api::send_mfa_sms`

Has Discord text a code for a ticket; it answers with the phone
number it went to, partly hidden.

## `Api::server_profile`

A server's profile, as its settings' Server Profile page and a server
tag's card show it: its name, icon and description, among more.

## `Api::modify_server_profile`

Changes a server's profile, as Server Profile's Save Changes does;
it takes Manage Server. Discord answers with the profile, and
GUILD_UPDATE.

## `Api::guild`

A server's guild object, with its settings.

## `Api::modify_guild`

Changes a server's settings, as Discord's Engagement, Boost Perks and
Safety Setup pages do; it takes Manage Server. Discord answers with
the guild, and GUILD_UPDATE.

## `Api::bans`

Up to [`BANS_PAGE`] of a server's bans, after a user's id, as Bans
fetches them; it takes Ban Members or View Audit Log.

## `Api::search_bans`

A server's bans of users named like `query`, or by id, up to 10,
as Bans' search asks; `user_ids` repeats for each.

## `Api::unban`

Lifts a ban, as Bans' Revoke Ban does, without a reason; Discord
sends GUILD_BAN_REMOVE.

## `Api::audit_log`

A page of a server's audit log, newest first: before an entry's id,
by one user, or of one action, as Audit Log asks; it takes View
Audit Log.

## `Api::search_members`

Members of a server as Members in its settings searches them, a
chunk at a time: `body` is Discord's `members-search` query. Discord
answers 202 while it indexes the server, with how many seconds to
wait before asking again.

## `Api::guild_invites`

A server's invites, as Invites in its settings lists them; it takes
Manage Server.

## `Api::revoke_invite`

Revokes an invite, as Invites' X does.

## `Api::guild_emojis`

A server's custom emoji, each with who uploaded it, as Emoji in its
settings lists them.

## `Api::guild_preview`

A server's preview: its name, its icon, how many of its members are
online, and the features it lists, as Discord's client asks for a
server's card.

## `Api::create_emoji`

Adds a custom emoji: `image` is a data URI. Discord answers with
the emoji.

## `Api::rename_emoji`

Renames a custom emoji, as Emoji's name field does.

## `Api::sticker_packs`

Discord's default sticker packs, as its own client offers them:
every account has them, so it takes no permission.

## `Api::guild_stickers`

A server's stickers, each with who uploaded it.

## `Api::create_sticker`

Uploads a sticker as Discord's client does: a form with `name`,
`tags`, `description` and the file, in that order. Discord answers
with the sticker.

## `Api::edit_sticker`

Changes a sticker's name, related emoji and description; its file
stays.

## `Api::incident_actions`

Pauses a server's invites or DMs until a time, or resumes them, as
Security Actions does: `body` has `invites_disabled_until`,
`dms_disabled_until` and `lockdown_duration_hours`. Discord answers
with the server's `incidents_data`, and GUILD_UPDATE.

## `Api::set_mfa_level`

Whether a server's moderators need two-factor authentication, 1, or
not, 0; only its owner may, with two-factor authentication on.
Discord answers with `{level}`.

## `Api::delete_guild`

Deletes a server, as only its owner may.

## `Api::transfer_guild`

Gives a server to `owner`, with the code emailed for it, or none
when two-factor authentication confirms it instead.

## `Api::send_guild_pincode`

Has Discord email the owner a code to give the server away.

## `Api::role_member_counts`

How many members hold each role, by role id.

## `Api::create_role`

Makes a role with `body`'s fields; it takes Manage Roles. Discord
answers with the role, and GUILD_ROLE_CREATE.
