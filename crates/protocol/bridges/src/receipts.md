# `receipts.rs`

What the messenger says of this account's own messages: delivered or
read, by whom. A one-to-one conversation counts its other person; a group
counts each of its other members, and a message is delivered or read once
all of them have it, as the messenger's own ticks show.

## `KEPT`

How many messages' receipts are kept: the oldest give way.

## `Acks::level`

Where the message stands once `others` people have to have it.

## `Receipts::note`

Notes that `sender` (empty in a one-to-one conversation) has the
message, or read it.

## `Bridges::others_of`

How many people must have a message of `room` for it to count: the
other person, or the group's other members.

## `Bridges::learned`

The receipts a page of messages carries, as levels for the room: what
the sidecar kept from before this run.

## `Bridges::receipt_event`

The `receipt` event: `{chat, message, kind, sender}`.
