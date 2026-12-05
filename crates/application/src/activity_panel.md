# `activity_panel.rs`

When the member list's Activity panel asks for its feed, and for who of it
this channel may show. Discord's client fetches the feed whenever it's due;
this asks only while a server's channel shows, and otherwise as it does:
not out of focus, disconnected or long idle, nor with the cards hidden and
a feed held.

## `FEED_IDLE_MS`

How long without input counts as idle for the feed, in milliseconds.

## `FeedAsks`

Where the feed's asking stands.

## `FeedAsks::due`

The feed may have changed since it was last asked for.

## `FeedAsks::held`

A feed came, even an empty one.

## `FeedAsks::quiet_since`

When the last input was, once there's been none for a while.

## `FeedAsks::people_asked`

The room whose people were asked for from this feed.

## `Application::ask_activity`

Asks for what the panel lacks, if it may ask now.

## `Application::feed_quiet_since`

Input stopped, or came again after stopping.

## `Application::forget_activity_feed`

Lets the feed go with the account it was of.
