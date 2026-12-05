# `live.rs`

The message events SelixyYap passes on live, from the gateway's dispatches.

## `live_events`

The live message events in one gateway event, learning the names it carries.
`message` is the message a MESSAGE_CREATE or MESSAGE_UPDATE carries,
parsed once by the caller. `session` is this gateway session's, which
tells this account's voice states from its other clients'.
