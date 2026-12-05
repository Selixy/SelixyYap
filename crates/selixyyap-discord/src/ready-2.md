# `ready.rs` (2)

## `Server::my_timeout`

This account's timeout here while it lasts, set on a copy of the
server when the service publishes it; see [`crate::marked`] for the
rest of what's this account's.

## `Server::premium_tier`

Its boost level, from 0 to 3, which raises everyone's upload limit
in it; see [`crate::api::upload_limit`].

## `Server::age_restricted`

Marked explicit or age-restricted as a whole (`nsfw_level` 1 or 3),
which lets age-restricted commands into all its channels.

## `Server::role_icons_allowed`

Whether its boosts, or Discord, let its roles have icons: the
`ROLE_ICONS` feature, which boost level 2 gives. Discord keeps a
role's icon after a server loses it, so without this a member list
would go on drawing icons the client doesn't.

## `Server::activity_feed`

What its owner chose about the member list's Activity panel; see
[`crate::activity_feed::shown_in`].

## `Server::mfa_level`

1 when its moderators need two-factor authentication, which its
owner then needs to delete it or give it away.

## `Server::emojis`

Its custom emoji, by name.

## `Server::stickers`

Its stickers, as READY or GUILD_CREATE gives them, which the sticker
picker offers.

## `Server::events`

Its scheduled events that haven't ended, soonest first, which its
header counts; see [`ScheduledEvent`].

## `Server::boosts`

How many boosts it has, and whether its owner shows the progress bar
toward the next goal at the top of its channel list.

## `Server::joined_at`

When this account joined it, as Discord's ISO 8601 time.

## `Server::unavailable`

Out of reach in a Discord outage: still listed, with what was last
known of it, until Discord sends it again. Not saved, since the next
start learns afresh.

## `Emoji`

A server's custom emoji.

## `Emoji::available`

Usable: a server that loses boosts keeps emoji it no longer has room for,
unavailable.

## `ScheduledEvent`

A server's scheduled event, which the header's "N Events" row counts and
lists; see <https://docs.discord.food/resources/guild-scheduled-event>.

## `ScheduledEvent::start`

When it starts, as Discord's ISO 8601 time.

## `ScheduledEvent::end`

When it ends, for one with an end.

## `ScheduledEvent::status`

1 scheduled, 2 active, 3 completed, 4 canceled.

## `ScheduledEvent::location`

Where it is, for one outside Discord, or the name of its channel.

## `ScheduledEvent::channel`

The channel of one in a voice or stage channel.

## `ScheduledEvent::interested`

How many are interested.

## `ScheduledEvent::parse`

A guild scheduled event object, from a guild object, the REST API or
a GUILD_SCHEDULED_EVENT_* dispatch.

## `ScheduledEvent::counts`

Scheduled or under way: the events Discord counts.

## `scheduled_events`

A server's scheduled events that count, soonest first, from a guild
object's `guild_scheduled_events`.

## `emojis`

A server's emoji list, from a guild object or GUILD_EMOJIS_UPDATE.

## `Channel::channel_type`

Discord's channel type, which an app's channel menu filters by.

## `Channel::parent`

The category the channel sits in.

## `Channel::topic`

What the channel is for, in Discord's markup, as its header shows
it; shared by the server's copies.

## `Channel::thread`

What a thread has besides; none for a channel.

## `Channel::announcement`

An announcement channel, whose threads are announcement threads and
never private.

## `Channel::archive_after`

How many minutes of quiet archive a thread started here, as the
channel's `default_auto_archive_duration` says; 0 when it doesn't.

## `Channel::forum`

What a forum has besides, whose messages are its posts' own; none
for another channel.

## `Channel::slowmode`

How many seconds each member waits between messages here, as
`rate_limit_per_user` says; 0 without slowmode.

## `Channel::stage`

A stage channel, among the voice channels, where no join sound plays.

## `Channel::media`

A media channel: a forum whose posts lead with pictures and videos.

## `Channel::nsfw`

Age-restricted, as its `nsfw` says.

## `Thread`

What a thread has that a channel doesn't; see
<https://docs.discord.food/topics/threads>.

## `Thread::owner`

Who started it.

## `Thread::private`

Only those in it, and those who may manage threads, see it.

## `Thread::archived`

Closed for inactivity or by hand: Discord stops listing it until a
message opens it again.

## `Thread::locked`

Only those who may manage threads write in it or open it again.

## `Thread::joined`

This account is a member, so it lists under its channel.

## `Thread::mute`

This account's mute in it, from its thread member.
