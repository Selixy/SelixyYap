# `discord.rs` (3)

## `Pictures::prefetch`

Fills the disk cache using a fixed worker pool and a deduplicated URL
queue, without decoding or retaining pictures. Its batch goes behind
everything shown. A foreground request promotes the same active job
rather than downloading that URL twice.

## `Pictures::start_prefetch`

Cancellation can leave a foreground emoji to warm in the background
even before an explicit prefetch call arrives.

## `Pictures::fetch`

Shows `urls`: those kept on disk at once, the rest as they download,
a few at a time, the newest batch asked for first, each in the order
given. One already on its way moves into this batch rather than going
twice, so what a picker shows now goes ahead of what it asked for as it
scrolled past. A picture whose download may work later is tried again,
after a wait every download keeps to; one that fails for good is logged
and left out, and its initial shows instead.

## `Pictures::cancel`

Calls off foreground jobs for `urls`, including promoted prefetches.
Emoji still warm the disk cache through the bounded background queue;
an already cache-only job stays there, even on duplicate cancellation.
A blocking decode finishes with its slots held but its result discarded.

## `PictureLoads::register`

Registers a single job or promotes the one already doing this URL.
Its guard is made before spawning, not inside the spawned future.

## `Pending`

A picture on its way, which [`PictureLoads::pending`] lists until it ends.

## `Pending::batch`

Its own batch, so it ends its own wait rather than a later one for
the same picture, asked for after this one was called off.

## `Pending::events`

Finishes a cache-only job atomically with checking for promotion.
A foreground request arriving afterwards creates a new cache read;
one arriving before this check uses the bytes already in hand.

## `Pending::show`

Cancellation and replacement may happen while a blocking decode runs.
Keep the identity check and send under the same lock as cancellation.

## `download_turn`

Waits out the shared backoff without holding a network turn. A request
may have queued before another download failed, so it must check again
after getting its turn, not just before joining the queue.

## `download`

Downloads a picture in its turn, trying again after the wait every
download keeps to while it may work later. The turn is held only while
downloading. A failure says whether it was for good, as an answer that
there is no such picture is, rather than one that may work later or a
download called off.

## `tests::marked`

`server` with the marks `marks` names for its channels by id, and
the defaults for the rest.

## `tests::with_threads`

`server` with `threads` and their marks.
