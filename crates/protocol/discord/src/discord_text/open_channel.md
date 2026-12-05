# `open_channel.rs`

The open channel: its loaded messages, sends waiting for Discord, and
the messages as the timeline last showed them.

## `NEW_MEMBER_MS`

How long after joining a server Discord marks a member as new.

## `Pending::files`

Files sent with it.

## `Run`

Messages loaded with no gap between them, and what's known of what's
before them.

## `Run::messages`

By snowflake, oldest first.

## `Run::complete`

The channel's first message is loaded.

## `Run::hidden`

The oldest message Discord sent that SelixyYap doesn't show, such as a
boost, when it's older than every loaded message, so earlier history
loads from before it.

## `Run::earliest`

The oldest message Discord sent, shown or not; earlier history is
before it.

## `Run::started`

Notes where a page that went in started, when that's before every
message, and that it reached the channel's first message when it's
short. Counting only the messages shown would stop at the first page
with a boost.

## `Run::fit`

Fits the latest page to what's kept: messages kept within its span
that it lacks were deleted while the channel wasn't followed, and
kept ones older than a full page that starts after them leave a gap,
so they go.

## `Run::keep_newest`

Keeps only the newest `count`; the older ones load again.

## `KEPT_ABOVE_VIEW`

Messages an open channel keeps above the oldest in view, beside the
newest [`KEPT_MESSAGES`].

## `LET_GO_AFTER`

How many more messages than it keeps an open channel takes in before it
lets go of its oldest, so it doesn't each time one comes.

## `Load`

Which page of a channel's history a load asks for.

## `Load::Latest`

The newest messages, which fit in with those kept.

## `Load::Earlier`

Those before the oldest shown.

## `Load::Later`

Those after the newest of a window of older messages.

## `Load::Around`

Those around a snowflake, which show as a window in place of the rest.

## `OpenChannel::members_of`

The channel whose member list shows here: a thread's channel, else
this one.

## `OpenChannel::shown`

The loaded messages the timeline shows: the channel's newest, which
live messages join, or while [`Self::latest`] keeps those, a window
of older ones around a message jumped to.

## `OpenChannel::latest`

The channel's newest messages while a window shows in their place.
They follow live events, keeping as many as a closed channel does,
and show again when the window reaches them or on returning to the
present, without asking Discord again.

## `OpenChannel::sent`

Nonces of messages sent from here, which keep their row as they arrive.

## `OpenChannel::deleted`

Messages deleted while the channel is open. A page asked for before
Discord deleted one can still carry it, and mustn't bring it back.

## `OpenChannel::reacting`

This account's reactions on their way to Discord, by message and
emoji: another click on one waits for it, as Discord's client does,
so a burst of clicks can't race.

## `OpenChannel::loading_earlier`

A page of earlier history is on its way.

## `OpenChannel::loading_later`

A page after the window is on its way.

## `OpenChannel::focusing`

The messages around one jumped to are on their way; until they come,
the timeline doesn't change.

## `OpenChannel::generation`

Counts the times what shows was replaced, rather than added to, so a
page asked for before is dropped when it comes.

## `OpenChannel::loaded`

A page of messages arrived, or was kept on disk, so there's something
to show.

Takes in a page that came. A window that reaches the newest messages
kept joins them; one that grows past [`KEPT_MESSAGES`] with earlier
pages lets go of its newest, below the rows on screen, which load
again.

## `OpenChannel::synced`

Its newest messages are as Discord has them: the latest page came,
and every live event since went in. Reopened while it is, it shows
what it kept without asking again.

## `OpenChannel::dirty`

Its messages changed since they last went to disk.

## `OpenChannel::originals`

The originals of replies on screen being looked up, each asked for
once; true for one Discord didn't answer for, which waits for the
channel to open again. One that's answered leaves, as its replies then
quote it, and a reply to it that comes later looks it up again.

## `OpenChannel::rendered`

Shown messages as the timeline last showed them, by snowflake, so a
change renders only the messages it changed. A message leaves when it
changes, and all leave when what they were rendered with changes.

## `OpenChannel::topic_sent`

The topic last sent with [`Event::Topic`], and the version of the
names it was rendered with when it mentions someone.

## `OpenChannel::open`

Opens a channel, or a thread `beside` the open channel, and starts
loading its latest messages. What was kept on disk shows meanwhile,
and the latest page fits in as it does for a channel kept in memory.

## `OpenChannel::detached`

A window of older messages shows in place of the newest.

## `OpenChannel::history`

How the shown messages reach the channel's ends, for
[`Event::HistoryLoaded`].

## `OpenChannel::refresh`

Loads the latest page again, after missing live events.

## `OpenChannel::latest_due`

Its latest page is still to come, so messages newer than those it
kept may be missing. Offline, what's kept is all there is for now.
