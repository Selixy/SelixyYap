# `chat.rs` (18)

## `DiscordCommand::RoleAction`

Do something on Roles in a Discord server's settings that Discord's
client does at once, without the bar.

## `DiscordCommand::Bans`

Do something on Bans in a Discord server's settings.

## `DiscordCommand::AuditLog`

A page of a Discord server's audit log; [`Event::AuditLogLoaded`]
follows.

## `DiscordCommand::Members`

A chunk of a Discord server's members, as Members searches them;
[`Event::MembersFound`] follows, after [`Event::MembersIndexing`]
while Discord indexes the server.

## `DiscordCommand::Invites`

What Invites asks of Discord; [`Event::InvitesLoaded`],
[`Event::InviteRevoked`] or [`Event::ServerPaused`] follows.

## `DiscordCommand::Emoji`

What Emoji asks of Discord; [`Event::EmojisChanged`] follows.

## `DiscordCommand::ServerPreview`

A server's preview, for the card that an emoji of it opens: how many of
its members are online, and whether Discover lists it.
[`Event::ServerPreview`] follows.

## `DiscordCommand::TagServer`

The profile of the server a server tag is from, for the tag's card.
[`Event::TagServer`] follows.

## `DiscordCommand::Stickers`

What Stickers asks of Discord; [`Event::StickersChanged`] follows.

## `DiscordCommand::action`

Boxed: a new sticker's form and file would make every command
bigger.

## `EmojiAction`

What Emoji asks of Discord. Each is followed by the server's emoji
again, as Discord's client fetches them after GUILD_EMOJIS_UPDATE.

## `EmojiAction::Upload`

A new emoji: its name and its picture, read for it.

## `StickerAction`

What Stickers asks of Discord; each is followed by the stickers again.

## `StickerAction::Upload`

A new sticker: what the form says, and its file, read for it.

## `StickerForm`

A sticker's name, related emoji, as a Unicode emoji or a custom emoji's
id, and description, which may be empty.

## `MembersQuery`

Which members Members asks Discord for: those named like `text`, in an
order, Discord's `sort`, 0 for its own, after a member's join time in
Unix milliseconds and user id, `limit` at most, 0 for Discord's chunk of
250.

## `MembersQuery::chunk`

How many Discord is asked for.

## `InvitesAction`

What Invites asks of Discord.

## `InvitesAction::Reload`

The list again, as after making one.

## `InvitesAction::Pause`

Pause invites, DMs or both for some hours, or resume both.

## `BansAction`

What Bans asks of Discord.

## `BansAction::More`

The next batch, after a user's id; [`Event::BansLoaded`] follows.

## `BansAction::Search`

Bans of users named, or by id, as Discord's search finds them;
[`Event::BansLoaded`] follows.

## `BansAction::Unban`

Lift a user's ban; [`Event::Unbanned`] follows.

## `RoleAction`

What Roles does at once: each but [`RoleAction::Members`] and
[`RoleAction::FindMembers`] is followed by [`Event::ServerSettingsSaved`]
with the roles as they then stand.

## `RoleAction::Create`

Make a role, "new role", and open it.

## `RoleAction::Duplicate`

Copy a role, as its draft stands, as `name`, just below it, and
open the copy.

## `RoleAction::Members`

The members holding a role; [`Event::RoleHolders`] follows.

## `RoleAction::FindMembers`

Members whose names start with a text, for Add Members;
[`Event::RoleCandidates`] follows.

## `MfaMethod`

A way to confirm with two-factor authentication, as Discord offers them.

## `MfaMethod::Passkey`

A passkey or security key, which takes Discord's app.

## `MfaMethod::App`

A code from an authenticator app.

## `MfaMethod::Sms`

A code Discord texts.

## `MfaMethod::Backup`

One of the account's backup codes.

## `SettingsSection`

A page of a Discord server's settings, as its sidebar lists them.

## `ServerPicture`

A picture of a Discord server's.

## `ServerPicture::Splash`

The invite background.

## `ServerPicture::RoleIcon`

The icon of the role open on Roles.

## `ServerPicture::Emoji`

A new emoji's or sticker's.

## `ServerSettingsPage`

What a page of a Discord server's settings shows, as Discord sent it.

## `ServerSettingsPage::Guild`

Engagement's and Boost Perks', which the guild object holds.

## `ServerSettingsPage::Bans`

The first batch of the server's bans.

## `ServerSettingsPage::AuditLog`

The audit log's newest page.

## `ServerSettingsPage::Members`

The newest members, as Members first finds them, and how many there
are in all.
