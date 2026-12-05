# `scheduled_event.rs`

A server's scheduled events: what one shows from its link, and being
interested in it. Discord's client resolves an event with
`GET /guilds/{guild}/scheduled-events/{event}`, reads this account's
subscriptions with `GET /users/@me/scheduled-events`, and subscribes
or unsubscribes with `PUT` or `DELETE` on
`/guilds/{guild}/scheduled-events/{event}/users/@me`; see
https://docs.discord.food/resources/guild-scheduled-event.

## `SCHEDULED`

An event that hasn't started yet, and one going on now.

## `INTERESTED`

The response of a subscription the Interested button makes.

## `Preview`

What a scheduled event shows from its link, from
`GET /guilds/{guild}/scheduled-events/{event}` with its user count.

## `Preview::description`

What the event says about itself, when it says anything.

## `Preview::starts_at`

When it starts and ends, as Discord timestamps them; an event
somewhere else always says when it ends.

## `Preview::channel`

The voice or stage channel it happens in, when it happens in one.

## `Preview::location`

Where it happens, when it happens somewhere else.

## `Preview::creator`

Who made the event, by the name Discord shows for them, when it
says.

## `Preview::interested_count`

How many people are interested, when Discord counts them.

## `Preview::active`

The event is going on now.

## `Preview::over`

The event has ended or was canceled, so interest can't change.

## `Preview::interested`

This account is interested in the event.

## `Preview::of`

The preview of a scheduled event object, with whether this
account is interested in it.

## `interested_in`

Whether the event `id` is among this account's subscriptions, from
`GET /users/@me/scheduled-events`: subscribed with an interested
response, as Discord's Interested button leaves it. A subscription to
one occurrence of a recurring event, with its exception id, is an
answer of its own and doesn't count for the series.
