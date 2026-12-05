# `open_channel.rs` (2)

## `OpenChannel::missed`

Live events may have gone by without it: offline, or behind on
them. It loads its latest page again when it next opens.

## `OpenChannel::earlier`

Loads the page before the oldest shown message, unless one is on
its way already; `false` when the first message is loaded, so there
is none.

## `OpenChannel::later`

Loads the page after the window's newest message, unless one is on
its way already; `false` when no window shows, or it reached the
newest messages kept, which then show with it.

## `OpenChannel::around`

Asks for the messages around the snowflake `order`, which show in
place of the rest once they come. Pages on their way are dropped.
Returns `false` without asking when the newest messages showing
reach back to it, as those kept on disk may when a channel opens
with few unread: they're what shows around it.

## `OpenChannel::reaches`

Whether the newest messages show, from before `order` on.

## `OpenChannel::present`

Shows the channel's newest messages again in place of a window, as
they were kept. A window on its way is dropped.

## `OpenChannel::replaced`

What shows is replaced: pages on their way are for what showed before.

## `OpenChannel::earliest`

The oldest message Discord sent that shows, or not; earlier history
is before it.

## `OpenChannel::join`

Once the window reaches the newest messages kept, they show with it.

## `OpenChannel::attach`

The window reaches the present: the newest messages kept join it,
newer as they are for following live events.

## `OpenChannel::shelve`

Keeps recent message metadata when closing, of the channel's newest
messages: a window goes. Decoded previews are owned by the shared
byte-bounded cache.

## `OpenChannel::trim`

Keeps only the newest [`KEPT_MESSAGES`]; the older ones load again.

## `OpenChannel::take_changes`

Its newest messages to keep on disk, once they've changed. An answer
only this account sees is never kept: it lives as long as the app.

## `OpenChannel::dismiss`

Hides the ephemeral message `item` for good, as Discord's "Dismiss
message" does, asking Discord nothing: there's no endpoint for it.
Returns whether it was here to hide.

## `OpenChannel::insert_latest`

Adds a message to the newest kept while a window shows.

## `OpenChannel::message`

A loaded message, shown or kept.

## `OpenChannel::live`

Applies a gateway event; returns whether the shown messages changed.

## `OpenChannel::names_changed`

Whether a name, avatar or role its messages show changed since they
were rendered, as a member list teaches them; it's dirty if so.

## `OpenChannel::let_go_above_view`

Lets go of the oldest messages well above those in view, once a
busy channel holds [`LET_GO_AFTER`] more than it keeps, so following
it doesn't hold every message that came; returns whether any went.
Only for a timeline that follows its newest message: rows above go
without moving it then. They load again as the timeline nears them.

## `OpenChannel::send`

Shows the message at once and sends it in the background.

## `OpenChannel::cancel`

Drops a message that failed to send; one still sending may arrive anyway.

## `OpenChannel::pin`

Pins a message, or unpins it. It shows so once Discord says it did.

## `OpenChannel::pinned`

Marks a message pinned or not, as Discord said it now is, ahead of
the gateway's update.

## `OpenChannel::react`

Adds this account's reaction, or removes it if it is there. The
change shows when the gateway reports it.

## `OpenChannel::react_shown`

Shows this account's reaction as added or taken back, without waiting
for the gateway, which says the same later and changes nothing then.

## `OpenChannel::remove_reactor`

Removes `user`'s reaction to `item` with `key`, as a moderator.

## `OpenChannel::reactors`

Who reacted to `item` with `key`: a page of them, as
[`Event::Reactors`].

## `OpenChannel::vote`

Votes for `answers` of `item`'s poll in place of this account's vote,
or takes it back with none. The change shows when the gateway
reports it.

## `OpenChannel::end_poll`

Closes this account's poll in `item` now.

## `OpenChannel::voters`

Who voted for `answer` of `item`'s poll: a page of them, as
[`Event::Reactors`] with the answer's id as its key.

## `OpenChannel::poll_message`

The loaded message `item` names, when it has a poll.

## `OpenChannel::visible`

Drops the previous view's decoded handles and asks only for media in
the new view. Cached previews can return without reading their files.

## `OpenChannel::originals_wanted`

The originals to ask Discord for, of the replies on screen Discord
said nothing about. One already loaded, or deleted while the channel
was open, needs no asking.

## `OpenChannel::load_originals`

Asks Discord for the originals of the replies on screen, one after
another.

## `OpenChannel::original`

What came of looking up an original: the replies quoting it show it,
or that it's gone. Without an answer, they say it couldn't be loaded.

## `OpenChannel::attachment`

A sent message's attachment at `index`.

## `OpenChannel::copy`

Downloads an attachment's picture for the clipboard: a GIF that plays
from a video gives its still.

## `OpenChannel::view_image`

Downloads an image attachment at viewing size, through Discord's media
proxy, and decodes it for the viewer.

## `OpenChannel::publish`

The channel as SelixyYap's timeline. Starts downloading image previews it
lacks. Messages that didn't change since the last time come from
[`OpenChannel::rendered`].
