# `search.rs`

A search of messages as Discord's search box takes it: words, and
filters such as `from:bob`, `in:general` and `has:image`, which become
the query string of `GET /guilds/{id}/messages/search` or
`GET /channels/{id}/messages/search`.

## `Query`

What a search's text asks for. Names are as typed; the service finds
the people and channels they name.

## `Query::content`

The words to find, without the filters.

## `Query::from`

`from:`, who wrote it.

## `Query::mentions`

`mentions:`, whom it mentions.

## `Query::channels`

`in:`, the server's channels it's in, without their `#`.

## `Query::has`

`has:`, what it carries, as Discord's `has` names it.

## `Query::min_id`

`after:` and `before:`, or `during:`: the snowflakes it falls
between, as `min_id` and `max_id`.

## `Query::pinned`

`pinned:true` or `pinned:false`.

## `HAS`

What `has:` takes, as Discord's search box offers it, and the name its
API gives each: a forwarded message is a snapshot.

## `DISCORD_EPOCH`

When Discord's snowflakes start: 2015 began, in Unix milliseconds.

## `Query::parse`

Reads a search's text: filters where a word starts with one, a
value in quotes when it has spaces, and the rest as the words to
find. A filter Discord doesn't know stays a word, as `http://` does.

## `Query::is_empty`

Whether it asks for nothing at all.

## `Query::params`

The query string for Discord, without the people and channels,
which the service adds by id.

## `tokens`

The words of a search, a quoted part, even after a filter's colon,
kept whole with its quotes.

## `day_span`

The snowflakes at the start of a day, `YYYY-MM-DD` in local time, and of
the next.

## `snowflake`

The smallest snowflake made at a Unix time in milliseconds.
