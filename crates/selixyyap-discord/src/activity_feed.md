# `activity_feed.rs`

The feed behind the member list's Activity panel, from
`GET /content-inventory/users/@me`: what people this account knows are
doing, marked live, or did lately. It isn't any one server's: the member
list shows those of its entries whose author can see the channel.

## `DURATION_SECONDS`

A trait's `type` saying how long an entry ran, in seconds.

## `IS_LIVE`

A trait's `type` saying whether an entry is going on now.

## `AGGREGATE_RANGE`

A trait's `type` saying what stretch of time an entry sums up.

## `RANGE_WEEK`

An [`AGGREGATE_RANGE`]'s `range` for a week.

## `AGGREGATE_COUNT`

A trait's `type` saying how many times something happened in its range.

## `Kind`

What an entry is about; each shows differently.

## `Kind::Game`

A game played, or being played.

## `Kind::Watched`

Something watched, or being watched.

## `Kind::TopGame`

The game most played this week.

## `Kind::Listened`

Music listened to, or being listened to.

## `Kind::TopArtist`

The artist most listened to this week.

## `Kind::Launched`

An Activity launched in a call.

## `Entry`

One card's worth of the feed.

## `Entry::title`

The game, what was watched, the artist or the Activity.

## `Entry::picture`

The address of its picture; see [`crate::activity`]'s for an icon's.

## `Entry::expires_ms`

When it stops being live, in Unix milliseconds.

## `Entry::at_ms`

When it was made, in Unix milliseconds.

## `Entry::hours`

How many hours a top game was played this week.

## `Entry::tracks`

How many tracks of a top artist were heard.

## `Entry::live_at`

Whether it is going on now: an entry marked live stops being so at
its expiry, as Discord's client counts it.

## `Person`

Someone a channel's panel may show, by the name and picture it shows them
by there.

## `Feed`

The feed as Discord answered it.

## `Feed::entries`

In Discord's ranked order.

## `Feed::refresh_token`

What the next request sends, for Discord to answer from where this
one left off.

## `Feed::wait_ms`

How long to wait before asking again.

## `Feed::stale_after_ms`

Set when Discord says when the feed is stale itself, with
`CONTENT_INVENTORY_INBOX_STALE`; asking waits for that then.

## `parse`

Reads Discord's answer, leaving out entries SelixyYap can't show.

## `shown_in`

Whether a server shows the panel, as Discord's client decides: what its
owner chose, else whether it has under 10,000 members.
