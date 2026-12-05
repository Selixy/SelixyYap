# `publisher.rs`

Publishing snapshots of the account: the first change after a quiet
spell goes out at once, and a burst of them together.

## `PUBLISH_GAP`

Snapshots go out at most this often.

## `Publisher::stale`

The account changed since the last snapshot; one goes out when `at`
comes, [`PUBLISH_GAP`] after the last.

## `Publisher::changed`

Notes that the account changed, so a snapshot goes out soon.

## `Publisher::due`

Waits until the next snapshot is due.

## `Publisher::publish`

Publishes the account as it is now.
