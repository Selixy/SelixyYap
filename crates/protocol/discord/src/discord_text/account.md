# `account.rs`

Commands about the account rather than a channel: finding people,
profiles, role members, member search, friends, the status, calls
ringing, message requests, a channel's pins and search, group DMs,
notification settings and invites.

## `command`

Carries out a command about the account, or gives back any other.

## `AVATAR_LIMIT`

The most of an avatar fetched for its colours, in bytes.

## `palette_avatar`

The address of a profile's avatar at 80 px, to take its theme from, when
it has Nitro and no theme of its own.

## `avatar_theme`

The first two colours of an avatar's palette, as Discord's client takes
them for a profile without a theme.

## `from_dialog`

Whether a member's change comes from a dialog, which waits for how it
went; a role, the end of a timeout, or a change to their voice is
chosen from the menu.

## `leave`

Carries out a choice from a Discord server's, category's or channel's
menu that makes, reads, changes or deletes a channel, and says how it went.
Leaves a Discord server or group DM, answering with [`Event::Left`].

## `mute`

Whether `muting` mutes, and for how many seconds; none for good.

## `notification_change`

A change to notification settings as the Discord service takes it.

## `change_person`

Carries out a choice from a DM's menu: a change to a relationship, a note
or a nickname, or to the DM itself. Each says how it went.

## `post_starters`

Forum posts' first messages from Discord, by room id, as their cards
show them.

## `places_used`

The places used as [`Event::PlacesUsed`] carries them.

## `emojis`

The favourite and used emoji, as the application keeps them.

## `invite_preview`

What an invite shows, as the application keeps it.

## `unix_seconds`

A Discord timestamp in Unix seconds; 0 for one Discord wrote oddly.

## `activity_feed`

Fetches the Activity panel's feed, retrying as Discord's client does, and
says when to ask again if the feed doesn't leave that to Discord.

## `FEED_WAIT_MS`

How long until asking again when Discord doesn't say, in milliseconds.

## `FEED_LEAST_WAIT_MS`

The least wait however Discord answers, in milliseconds.
