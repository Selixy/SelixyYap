# `tracker.rs`

The account as the gateway session sees it: servers, voice, DMs, friends
and settings, kept current from dispatched events.

## `FRIEND`

Relationship types: a friend, someone blocked, and friend requests to and
from this account.

## `Kept`

The lists of people the last snapshot gave, each kept with a fingerprint
of what made it.

## `Kept::conversations`

By DM id.

## `People`

The lists of people in a snapshot.

## `Marks`

Whether a DM is muted and unread, its mentions and the last message
read, as [`Unreads::private_marks`] gives them.

## `shared`

The list `kept` holds when `inputs`, the fingerprint of what makes it,
is the same as when it was made; otherwise a new one.

## `fingerprint`

A hash of what makes a list, to tell whether it changed.

## `Known`

What Discord says of a friend or a DM's person.

## `Known::activity`

Their custom status, else what they're doing, on one line.

## `VoiceEntry::session`

The voice session, which a stream connection reuses.

## `VoiceEntry::muted`

Muted and deafened by themselves, and by the server.

## `Tracker`

The account's servers and voice channels, kept current from gateway events.

Discord orders by the newest message, or when the DM opened.

Each DM closed leaves one more kept than listed.

## `Tracker::session`

This gateway session, from READY; a voice state of this account with
another is on another client.

## `Tracker::premium`

This account's Nitro, as [`Account::premium_type`].

## `Tracker::mfa`

Whether this account has two-factor authentication on.

## `Tracker::email`

Whether it has an email address, as [`Account::has_email`].

## `Tracker::servers`

Changed through [`Self::server_mut`], which copies one a snapshot
still shares.

## `Tracker::published`

Each server as the last snapshot marked it, by id.

## `Tracker::emptied`

The map [`Self::published`] was before the last snapshot, emptied,
for the next to fill.

## `Tracker::kept`

The lists of people the last snapshot gave.

## `Tracker::voice`

Where each user is in voice, by server and user id; DM and group DM
calls go under [`PRIVATE`].

## `Tracker::voice_started`

When each busy server voice channel's session started, in Unix
seconds, by channel id; shared with snapshots while it stays the
same.

## `Tracker::calls`

The calls in DMs and group DMs, by channel id, with whom each rings.

## `Tracker::my_roles`

This account's roles, by server id.

## `Tracker::private`

DMs and group DMs.

## `Tracker::presences`

What friends and DM people are doing: whether they're around, the
line under their name, and their activities in full.

## `Tracker::friends`

The account's friends, by user id.

## `Tracker::blocked`

Those this account blocked, by user id.

## `Tracker::ignored`

Those this account ignores, by user id.

## `Tracker::nicknames`

The nicknames this account gave its friends, by user id.

## `Tracker::friends_since`

When its friendships began, in Unix milliseconds, by user id.

## `Tracker::order`

The server list's order and folders, from the settings.

## `Tracker::status`

This account's status and custom status, from its settings.

## `Tracker::afk_timeout`

How long nobody uses SelixyYap before it's away, in seconds, from the
settings.

## `Tracker::show_game`

Whether the account shares the game it plays, from the settings, and
the game it shows.

## `Tracker::status_settings`

The settings' `status`, as Discord last sent it: what a change to the
status, custom status or game sharing starts from.

## `Tracker::display`

How things show, and the `appearance` and `text_and_images` it's read
from, which a change to it starts from.

## `Tracker::nsfw_allowed`

Whether Discord lets the account see age-restricted content, and
whether its settings offer age-restricted commands in DMs.

## `Tracker::privacy`

The settings groups of the privacy page.

## `Tracker::here`

What this session and another of this account's show it doing, and
the two together as its own profile shows them.

## `Tracker::soundboard_volume`

The soundboard's volume and join sounds, from the settings.

## `Tracker::requests`

Friend requests by user id: whether each came to this account, whether
Discord took it for spam, and when it was sent.
