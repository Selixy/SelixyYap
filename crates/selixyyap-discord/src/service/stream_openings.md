# `stream_openings.rs`

Streams being started or watched: each waits for Discord to name its
server, or gives up after a while.

## `OPEN_TIMEOUT`

How long a stream waits for Discord to assign its server.

## `StreamOpenings`

The streams waiting for their server, by stream key.

## `PendingStream`

A stream started or watched, waiting for its server.

## `StreamOpenings::go_live`

Starts sharing to the voice channel this account is in.

## `StreamOpenings::watch`

Starts watching a stream in the voice channel this account is in.

## `StreamOpenings::end`

Ends this account's stream, or stops watching someone else's.

## `StreamOpenings::awaits`

Whether a stream server update is for a stream waiting here, rather
than one moving a stream under way.

## `StreamOpenings::apply`

Passes a stream dispatch to the streams being opened, and answers those
that are now ready or that Discord refused.

## `StreamOpenings::voice_changed`

Answers the streams whose server Discord already named once this
account's voice session is known too, as when it arrives after them.

## `StreamOpenings::finish`

Answers a stream once its server and this account's voice session are
known, or keeps it waiting.

## `StreamOpenings::timed_out`

Gives up on every stream once Discord took too long to assign one.
