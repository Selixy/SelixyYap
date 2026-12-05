# `read_acks.rs`

Acknowledging reads on Discord: reads within a second go together, as
one acknowledgement for a single channel or one bulk acknowledgement for
several, such as a whole server marked read.

## `ACK_DELAY`

Reads within this long go to Discord as one acknowledgement per channel.

## `ReadAcks::waiting`

The newest read message per channel, waiting to be acknowledged.

## `ReadAcks::read`

Acknowledges `message` in `channel` with the next batch.

## `ReadAcks::forget`

Drops a read of `channel` still waiting, as one marked unread since.

## `ReadAcks::send_when_due`

Sends the batch once it's due.
