# `chat.rs` (23)

## `Event::ProfileSaved`

Whether Discord took the change to this account's profile in a
server, or its main one, or why not.

## `Event::MfaRequired`

Discord holds a request back until this account confirms with
two-factor authentication, by one of `methods` in Discord's order;
[`DiscordCommand::FinishMfa`] or [`DiscordCommand::CancelMfa`]
answers it by `id`.

## `Event::MfaFinished`

Whether Discord took a confirmation, or why not; the prompt stays
open for another try when it didn't.

## `Event::MfaTexted`

Where Discord texted a code for a prompt, or why it didn't.

## `Event::ServerSettingsLoaded`

A page of a Discord server's settings, by its server id, as
[`DiscordCommand::ServerSettings`] asked, or why Discord didn't give
it.

## `Event::ServerPicture`

The picture [`DiscordCommand::ServerPicture`] read, from `path`, or
why it can't be one.

## `Event::ServerSettingsChanged`

A Discord server's settings changed, by its server id, as
GUILD_UPDATE gives them, for its open settings to follow.

## `Event::ServerSettingsSaved`

The page Discord took the change to a server's settings on, as it
now stands, or why Discord didn't take it.

## `Event::ServerRoleChanged`

A role was made or changed elsewhere, or by this account, as
GUILD_ROLE_CREATE and GUILD_ROLE_UPDATE give it, for an open Roles
to follow; its member count isn't known.

## `Event::BansLoaded`

Bans Discord sent for [`BansAction::More`] or [`BansAction::Search`],
or why not.

## `Event::AuditLogLoaded`

The audit log page [`DiscordCommand::AuditLog`] asked for, or why
Discord didn't send it.

## `Event::MembersFound`

The members [`DiscordCommand::Members`] asked for, and how many
match in all, or why Discord didn't send them.

## `Event::MembersIndexing`

Discord is indexing the server before it can search its members.

## `Event::InvitesLoaded`

A server's invites again, or why not.

## `Event::InviteRevoked`

Whether Discord revoked an invite.

## `Event::ServerPaused`

When a server's paused invites and DMs now resume, or why Discord
didn't pause or resume them.

## `Event::ServerPreview`

How many of a server's members are online, and whether Discover lists
it, as [`DiscordCommand::ServerPreview`] asked for the card of one of
its emoji; or why Discord didn't answer.

## `Event::TagServer`

What a server tag's card shows of the server it's from, as
[`DiscordCommand::TagServer`] asked.

## `Event::EmojisChanged`

Whether what Emoji asked of Discord went, uploading or not, and the
server's emoji after it, when Discord sent them.

## `Event::StickersChanged`

The same for Stickers: `form` for an upload or an edit.

## `Event::ServerStickers`

A server's stickers changed, as GUILD_STICKERS_UPDATE gives them,
for an open Stickers.

## `Event::Unbanned`

Whether Discord lifted a user's ban, or why not.

## `Event::ServerBan`

Someone was banned elsewhere, or unbanned, as GUILD_BAN_ADD and
GUILD_BAN_REMOVE say, for an open Bans to follow.

## `Event::RoleHolders`

The members [`RoleAction::Members`] found holding a role, or why
not.

## `Event::count`

How many hold it, after a change to them.

## `Event::RoleCandidates`

The members [`RoleAction::FindMembers`] found for a text.

## `Event::Left`

Whether this account left a Discord server or group DM, by its
server or room id, or why not.

## `Event::ServerDeleted`

Whether Discord deleted a server, or why not.

## `Event::ServerTransferred`

Whether Discord gave a server away, or why not.

## `Event::ServerPincodeSent`

Whether Discord emailed the code to give a server away, or why not.

## `Event::InviteMade`

The code of the invite [`DiscordCommand::CreateInvite`] made to a
channel, by its room id, or why Discord made none.

## `Event::InviteSent`

Whether [`DiscordCommand::SendInvite`] sent a Discord user an
invite to the channel by its room id, or why not.

## `Event::InviteResolved`

What the invite [`DiscordCommand::ResolveInvite`] looked up by its
code shows, or why Discord showed nothing.

## `Event::JoinCaptcha`

The address of the page with a captcha Discord asked for before
joining by the invite with this code.

## `Event::ServerJoined`

The server [`DiscordCommand::JoinServer`] joined by the invite with
this code, or why it didn't.

## `Event::EventResolved`

What the scheduled event [`DiscordCommand::ResolveEvent`] looked
up by its id shows, or why Discord showed nothing.

## `Event::EventInterestSet`

Whether [`DiscordCommand::SetEventInterest`] marked this account
`interested` in the event with this id, or why it didn't.

## `Event::GiftResolved`

What the gift [`DiscordCommand::ResolveGift`] looked up by its
code shows, or why Discord showed nothing.

## `Event::GiftRedeemed`

Whether [`DiscordCommand::RedeemGift`] redeemed the gift with
this code, or why it didn't.

## `Event::OAuthResolved`

What the authorization [`DiscordCommand::ResolveOAuth`] looked
up by its link's query shows, or why Discord showed nothing.
