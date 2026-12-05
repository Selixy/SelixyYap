# `chat.rs` (20)

## `ServerEmoji`

A server's custom emoji, as Emoji lists it.

## `ServerEmoji::available`

Usable: a server that lost boosts keeps emoji past its slots,
unavailable.

## `ServerEmoji::user`

Who uploaded it, when Discord says.

## `ServerEmoji::picture`

Its picture's address, the one the emoji picker shows.

## `ServerSticker`

A server's sticker, as Stickers lists it.

## `ServerSticker::format`

Discord's `format_type`: 1 PNG, 2 APNG, 3 Lottie, 4 GIF.

## `ServerSticker::user_id`

Who uploaded it, by id, and as a user when Discord says.

## `ServerSticker::picture`

Its picture's address; none for Lottie, which isn't drawn.

## `ServerInvite`

An invite to a Discord server, as Invites lists it.

## `ServerInvite::channel`

The channel it leads to, as `#name`.

## `ServerInvite::max_uses`

Its limit, 0 for none.

## `ServerInvite::expires`

When it expires, in Unix seconds; none for never.

## `ServerInvite::roles`

The roles it gives, by id.

## `ServerInvite::bypass`

New members skip join applications.

## `RoleMember`

A member holding a role, as Manage Members lists them.

## `GuildSettings`

A Discord server's settings, as its Engagement and Boost Perks pages
show them.

## `GuildSettings::system_channel`

The channel system messages go to, by its Discord id.

## `GuildSettings::system_flags`

Which system messages Discord leaves out, each bit suppressing one:
Discord's `system_channel_flags`.

## `GuildSettings::default_notifications`

Whether members who set nothing are notified of every message, 0,
or only of mentions, 1.

## `GuildSettings::afk_channel`

The voice channel idle members move to, by its Discord id, and
after how many seconds.

## `GuildSettings::banner`

The addresses of its banner and invite background, when set.

## `GuildSettings::premium_tier`

Its boost level, 0 to 3, and Discord's features, which the level
unlocks, such as `BANNER`.

## `GuildSettings::verification_level`

Safety Setup's: what members must have done before they may talk,
0 nothing to 4 a verified phone; whose images Discord filters, 0 no
one, 1 those without roles, 2 everyone's; and whether moderators
need two-factor authentication, 1, or not, 0.

## `GuildSettings::invites_paused_until`

When paused invites and DMs resume, in Unix seconds.

## `GuildSettings::extra_emoji_slots`

The emoji slots its boosts add to each kind's 50, when Discord says.

## `GuildSettings::has`

Whether Discord gives the server a feature.

## `ServerProfile`

A Discord server's profile, as Server Profile shows it.

## `ServerProfile::icon`

The address of its icon, when it has one; see
[`DiscordCommand::Pictures`].

## `ServerSettingsChange`

What saving a page of a Discord server's settings changes: each field
that does.

## `ServerSettingsChange::icon`

A new icon, or `None` to remove it.

## `ServerSettingsChange::Guild`

Engagement's and Boost Perks', saved with `PATCH /guilds/{id}`.

## `ServerSettingsChange::system_channel`

A channel by its Discord id, or `None` for none.

## `ServerSettingsChange::MfaLevel`

Whether moderators need two-factor authentication, 1, or not, 0,
saved with `POST /guilds/{id}/mfa`.

## `ServerSettingsChange::Roles`

Roles': the roles that move, as `(id, position)`, then the open
role, if it changed.

## `OwnProfile`

This account's profile as its editor shows it, in a Discord server or
its main one: what it set, each empty where it goes by `fallback`.

## `OwnProfile::name`

The server nickname, or the display name.

## `OwnProfile::avatar`

The addresses of its avatar and banner, when set; see
[`DiscordCommand::Pictures`].

## `OwnProfile::accent`

The main profile's banner colour; a server has none of its own.

## `OwnProfile::fallback`

What shows where a field is empty: in a server, the main profile;
in the main profile, the username and Discord's default avatar.

## `ProfilePicture`

A picture of a profile.

## `PickedPicture`

A picture chosen for a profile: the file Discord takes, by its type and
bytes, and a preview at the size the editor shows it.

## `ProfileChange`

What changes in this account's profile: each field that does, a
picture to `None` to go by [`OwnProfile::fallback`] again, as an empty
text does.

## `ProfileChange::name`

The server nickname, or the display name.

## `ProfileChange::accent`

The main profile's banner colour, `None` for Discord's default.
