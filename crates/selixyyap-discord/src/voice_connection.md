# `voice_connection.rs`

A connection to a Discord voice server, as calls and Go Live streams both
make one: the voice gateway, version 8 as Discord's clients use it; UDP
with Discord's transport encryption; and DAVE for what's end-to-end
encrypted. `call_connection.rs` and `stream_connection.rs` run the media.

## `VERSION`

The voice gateway version Discord's clients use, as Discord-video-stream
does.

## `gateway_url`

The voice gateway's address. A test server on this machine may give a
plain WebSocket address.

## `heartbeat`

The heartbeat interval the voice server asks for, in milliseconds, held
to a sane range.

## `Closed`

The voice gateway closed, with Discord's close code if it gave one:
4014 means this account was disconnected from the call, 4006 that its
session is no longer valid.

## `Incoming`

A message from the voice gateway: its op and data, or a DAVE event.

## `receive`

The next message, noting its sequence number for heartbeats to
acknowledge: version 8 numbers JSON messages in `seq`, and binary ones in
their first two bytes.

## `dave_json`

DAVE's JSON ops, and who's connected, as the voice model knows them.
Its parser for a whole message wants `op` first and nothing after `d`,
which version 8's `seq` breaks, so only the data goes through it.

## `binary`

A binary DAVE message and its sequence number. Version 8 puts the number
before the opcode; the voice model reads from the opcode on.

## `DISCOVERY_WAIT`

How long address discovery waits for an answer before it asks again,
and how many times it asks. One lost packet, on the way there or back,
no longer ends the connection; a voice server that never answers still
fails after five seconds, as it did with a single ask.

## `discover`

Discord's address discovery: the server tells the client its public
address and port, which it then selects the protocol with.

## `discover_waiting`

Asks up to [`DISCOVERY_ASKS`] times, `wait` apart, and takes the first
answer it can read. Anything else that arrives is passed over, so a
stray packet can't end the connection either.

An ICMP "port unreachable" for an earlier packet, which

## `discovered`

The address and port in an address discovery answer.

## `Identity`

Who a connection identifies as, and with which server.

## `Identity::server_id`

A call's server, or its DM; a stream's RTC server.

## `Identity::streams`

The video identify announces: a call's camera, or a stream's screen.

## `Identity::user`

This account, and the DAVE group's id, as far as it's known.

## `Connection`

A connection after its handshake.

## `Connection::codec`

The video codec Discord chose, if it said.

## `Connection::early`

Gateway messages that arrived during the handshake.

## `Connection::seq`

The last sequence number the server sent, for heartbeats.

## `Connection::open`

Identifies, offers `codecs`, and agrees encryption. DAVE starts
knowing `known` are in the call.

## `Connection::resume`

Opens the voice gateway again after it dropped, carrying on the same
session: the UDP socket, its keys and DAVE's group stay as they were.

## `Connection::acked`

The round trip a heartbeat ACK (op 6) measures: from the
heartbeat's nonce, the time it left, until now.

## `Connection::handle`

Answers DAVE; other messages go back to the caller.

## `announced`

Someone a voice gateway message says is in the call, for DAVE's check of
the people proposed into its group: speaking (5) and video attributes
(12) carry one; op 11, which lists them, goes to DAVE itself.

## `tests::reads_daves_json_messages`

As version 8 sends them: `seq` after `d`.

## `tests::voice_server`

A voice server on this machine that passes over the first `lost`
asks, then answers each later one after a stray and a short packet.
Returns its socket's address and the asks it got.
