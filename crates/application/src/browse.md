# `browse.rs`

Discord's Browse Channels for a Community server: every channel this
account sees, by category, each with a box ticked while its channel list
follows it, and each category with a switch that follows every channel in
it. It opens from the top of the server's channel list in place of a
conversation, as Discord's client opens it. Ticking a box follows the
channel and lists only the channels followed, turning Show All Channels
off; with none followed yet, every box shows ticked, and clearing one
follows all the others. The rows are kept only while it shows.

## `BrowseChannels`

Browse Channels on screen, for the server navigated to.

## `BrowseChannels::server`

The server's id.

## `BrowseChannels::rows`

Channels outside any category first, then each category's heading
and its channels, in Discord's order.

## `BrowsedChannel`

A channel or a category's heading in Browse Channels.

## `BrowsedChannel::id`

Its room id.

## `BrowsedChannel::topic`

What the channel is for, its first line as plain text, with whom and
what it mentions by name.

## `BrowsedChannel::followed`

Its box is ticked, or a category's switch on.

## `BrowsedChannel::by_category`

Followed through its category, which only unfollowing the category
changes.

## `AppState::offers_browse`

Whether a server's channel list opens Browse Channels: a Community
server's, while Discord is connected.

## `Application::open_browse`

Opens Browse Channels for the server navigated to, a Community
server, in place of its conversation.

## `Application::refresh_browse`

Shows Discord's latest word on Browse Channels, or closes it when
the server no longer offers it.

## `Application::browse_rows`

A server's rows in Browse Channels: its channels this account sees,
not threads, under their categories, in the order its channel list
has them.

## `Application::browse_follow`

Ticks a channel's box in Browse Channels, or a category's switch,
or clears it, as Discord's client does: with Show All Channels on,
it turns it off too, and with none followed yet, follows every
channel this account sees but one cleared. The boxes change when
Discord confirms it.
