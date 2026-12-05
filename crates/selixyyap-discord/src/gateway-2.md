# `gateway.rs` (2)

## `Gateway::watch_stream`

Starts watching someone's stream, answered like [`Self::create_stream`].

## `Gateway::delete_stream`

Ends this account's own stream, or stops watching someone else's.

## `Gateway::request_soundboard_sounds`

Asks for these servers' soundboard sounds, which Discord sends as one
SOUNDBOARD_SOUNDS for each.

## `Gateway::request_channel_info`

Asks when the session of each of a server's busy voice channels
started, as the web client does when the server opens. Discord
answers with CHANNEL_INFO, and says when one starts or ends with
VOICE_CHANNEL_START_TIME_UPDATE. It asks for the channels' statuses
too, unused, as the web client always asks for both.

## `Gateway::request_members`

Asks for these members' server profiles, which arrive as GUILD_MEMBERS_CHUNK.

## `Gateway::search_members`

Asks for up to `limit` members whose names start with `query`; they arrive as a
GUILD_MEMBERS_CHUNK carrying `nonce`.

## `Gateway::next`

The next dispatched event; an error ends the session.

## `Gateway::rate_limited`

Discord refused a command for being sent too often. Only member
requests are limited this way, per server; SelixyYap holds them back for
as long as Discord asks.

## `Gateway::close`

Closes the connection, which ends the session.

## `Limiter`

Keeps commands under Discord's limit on what a connection sends.

## `Limiter::sent`

When the commands of the last window went.

## `Limiter::free_at`

When the next command may go.

## `Connection`

One connection to the gateway, and the session it carries on.

## `Connection::acked`

Discord acknowledged the last heartbeat; a connection that stops
answering is dead, and resumes.

## `Connection::session_id`

The session, and where it resumes, from READY.

## `Connection::presences`

Presence updates, which Discord allows 5 of in 20 seconds; the
latest waits, replacing any before it, while that's used up.

## `Connection::resumes`

Resumes tried since Discord last confirmed one.

## `Connection::run`

Carries the session until the gateway closes it or it ends; then
passes on why.

## `Connection::serve`

Sends commands and heartbeats and passes on events until the gateway
closes the connection, or it's lost.

## `Connection::handle`

Acts on a message from the gateway, returning it if it's an event.

## `Connection::write`

Sends a command on this connection, counting it against the send
limit unless it's a heartbeat.

## `Connection::greeted`

Reads HELLO and sets the heartbeat from it.

## `Connection::resume`

Connects again and resumes the session after the connection was
`lost`; Discord then replays what was missed, ending with RESUMED.
Passes on `lost` when the session can't resume.

## `Inflater`

The gateway's zlib-stream compression: one zlib stream through the whole
connection, each payload ending with a sync flush, so a payload may come
in more than one message.

## `Inflater::partial`

A payload's start, until its last message comes.

## `FLUSHED`

The end of each payload: zlib's sync flush marker.

## `MAX_PAYLOAD`

The most one payload may inflate to. READY is the largest, a few MiB on
an account in many servers.

## `KEPT_BUFFER`

Buffers larger than this go after the payload that needed them, rather
than staying for the connection's life.

## `Inflater::push`

Takes the next message, returning the payload it completes.

## `inflate`

Inflates all of `compressed` into `out`.

## `secure`

Whether a gateway address keeps the token it's sent private: TLS, or a
test server on this machine.

## `tests::Discord`

Discord's gateway, played in the test.

## `tests::Discord::accept`

Takes the next connection, greeting it with a heartbeat interval.

## `tests::Discord::session`

A session that's READY, with the connection Discord holds.

## `tests::Peer`

One connection, from Discord's side.

## `tests::Peer::heartbeats`

Heartbeats received and acknowledged.

## `tests::Peer::command`

The next command other than a heartbeat; heartbeats are
acknowledged and counted.

## `tests::deflated`

Compresses payloads as Discord's gateway does, sharing one stream.
