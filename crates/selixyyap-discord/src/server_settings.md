# `server_settings.rs`

A Discord server's settings, as its Server Settings pages show them,
read from Discord's answers. Each page's are fetched when it opens and
dropped when it closes; see "Server settings" in docs/discord/server-settings.md.

## `ServerProfile`

A server's profile, as Server Profile shows it.

## `ServerProfile::icon`

The address of its icon, when it has one.

## `parse_profile`

A server's profile from `GET /guilds/{id}/profile`.

## `GuildSettings`

What a server's Engagement and Boost Perks pages show, from `GET
/guilds/{id}` or a GUILD_UPDATE.

## `GuildSettings::system_channel`

The channel system messages go to, by id.

## `GuildSettings::system_flags`

Which system messages Discord leaves out: Discord's
`system_channel_flags`, each bit suppressing one.

## `GuildSettings::default_notifications`

Whether members who set nothing are notified of every message: 0,
or only of mentions: 1.

## `GuildSettings::afk_channel`

The voice channel idle members move to, by id, and after how many
seconds.

## `GuildSettings::banner`

The addresses of its banner and invite background, when set.

## `GuildSettings::premium_tier`

Its boost level, 0 to 3, and Discord's features, which the level
unlocks, such as `BANNER`.

## `GuildSettings::verification_level`

What Safety Setup sets: what members must have done before they
may talk, 0 none to 4 a verified phone; whose images Discord
filters, 0 no one, 1 those without roles, 2 everyone; and whether
moderators need two-factor authentication, 1, or not, 0.

## `GuildSettings::invites_paused_until`

When its paused invites and DMs resume, in Unix seconds, from its
`incidents_data`.

## `GuildSettings::extra_emoji_slots`

The emoji slots its boosts add to each kind's 50, from its
`premium_features`, when Discord sends them.

## `parse_guild`

A server's settings from its guild object, whose fields come at its top
or, as READY has them, under `properties`.

## `parse_incidents`

When a server's paused invites and DMs resume, in Unix seconds, from
its `incidents_data`.

## `Invite`

An invite to a server, as Invites in its settings lists it.

## `Invite::channel`

The channel it leads to, by id and name.

## `Invite::channel_type`

Discord's channel type number for [`Invite::channel`].

## `Invite::voice`

Whether [`Invite::channel`] is a voice or stage channel.

## `Invite::max_uses`

Its limit, 0 for none.

## `Invite::expires`

When it expires, in Unix seconds; none for never.

## `Invite::roles`

The roles it gives, by id.

## `Invite::bypass`

It skips join applications: Discord's `IS_APPLICATION_BYPASS` flag.

## `parse_invite`

An invite from `GET /guilds/{id}/invites`.

## `INVITE_BYPASS`

Discord's invite flag for an invite that skips join applications.

## `FoundMember`

A member as Members' search finds them.

## `FoundMember::joined_at`

When they joined the server, in Unix milliseconds.

## `FoundMember::timed_out_until`

Until when they're timed out, and when Discord last saw them send
unusual DMs, in Unix milliseconds; 0 for neither.

## `FoundMember::flags`

Discord's member `flags`, which mark a quarantined name.

## `FoundMember::spammer`

Discord flagged the account for spam.

## `FoundMember::bot`

A bot's account, which can't be given a server.

## `FoundMember::join_source`

How they joined: Discord's `join_source_type`, the invite's code,
and an integration's type.

## `SPAMMER`

Discord's user flag for an account it suspects of spam.

## `parse_members_search`

The members of a `members-search` answer, and how many match in all.

## `Ban`

Someone banned from a server, as Bans lists them.

## `Ban::reason`

Why, as the moderator gave it; none from a GUILD_BAN_ADD.

## `BannedUser`

A banned user, as the ban gives them: banned users may share no server
with this account, so their names aren't learned.

## `BannedUser::avatar`

The address of their avatar, or Discord's default one.

## `parse_ban`

A ban from `GET /guilds/{id}/bans`, its search, or a GUILD_BAN_ADD,
whose `user` Discord's client needs; one without is skipped.

## `parse_banned_user`

A user object, as a ban carries it.

## `GuildEmoji`

A server's custom emoji, as Emoji in its settings lists it.

## `GuildEmoji::available`

A server that lost boosts keeps emoji it no longer has room for,
unavailable.

## `GuildEmoji::user`

Who uploaded it, which `GET /guilds/{id}/emojis` says and the
gateway doesn't.

## `parse_emoji`

An emoji from `GET /guilds/{id}/emojis` or its `POST`.

## `GuildSticker`

A server's sticker, as Stickers in its settings lists it.
