# `gateway.rs`

Discord's main gateway, as a user client: identify, heartbeats, and
dispatched events. Voice media goes through the voice connection
(`voice_connection.rs`); this only carries the voice state and voice server
details it needs to connect.

A lost connection resumes the session where it can, as Discord asks of
every client: SelixyYap connects to the session's resume address, sends RESUME
with the last sequence number, and Discord replays what was missed. A new
IDENTIFY, which Discord limits, follows only when Discord won't resume,
and [`Reconnects`] spaces those out and caps them. SelixyYap also keeps under
Discord's limit on what a connection sends, in the connection's own task,
so commands held back don't hold back the heartbeats.

## `QUERY`

What the web client asks of the gateway: JSON, compressed as one zlib
stream for the whole connection.

## `CAPABILITIES`

The capability bits the web client sends, as used by mautrix-discord.

## `Closed`

Discord closed the gateway, with its close code.

## `Closed::is_final`

Close codes after which reconnecting with the same token can't help.

## `Closed::ends_session`

Close codes after which the session can't resume: an unknown sequence
number, or a session that timed out.

## `Invalidated`

Discord ended the session, so the next connection must identify again.

## `SEND_LIMIT`

Discord allows 120 gateway commands a minute on a connection; SelixyYap keeps
a margin for heartbeats.

## `PRESENCE_LIMIT`

Discord allows 5 presence updates in 20 seconds, which the web client
keeps to.

## `presence_window`

How long [`PRESENCE_LIMIT`] updates take: Discord's 20 seconds, or 300 ms
in unit tests and against the test server, which has no such limit, so
that tests changing the status don't wait out Discord's.

## `MEMBERS_HELD`

The longest SelixyYap holds back member requests for a server when Discord
asks it to wait.

## `RESUME_TRIES`

How many times a lost connection tries to resume before SelixyYap identifies
again.

## `RESUME_WAIT`

A resume that didn't hold waits this long, doubled with each try so far,
and up to this long more, before the next.

## `IO_TIMEOUT`

How long opening a connection, Discord's HELLO, or sending may take before
SelixyYap gives up on the connection.

## `FIRST_RETRY`

The first wait before connecting again, which doubles with each session
that fails, up to [`LAST_RETRY`].

## `STABLE`

A session up this long counts as working, and the wait starts over.

## `IDENTIFY_LIMIT`

The most IDENTIFYs SelixyYap sends in [`IDENTIFY_WINDOW`]. Discord flags
accounts that keep identifying, so SelixyYap stops rather than go past this.

## `TooManyIdentifies`

SelixyYap sent [`IDENTIFY_LIMIT`] IDENTIFYs within the hour, and stopped.

## `Reconnects`

When to connect again after a session ends, so a session that keeps
failing doesn't identify over and over.

## `Reconnects::retry`

The wait before the next connection, before its jitter.

## `Reconnects::identifies`

When the IDENTIFYs of the last [`IDENTIFY_WINDOW`] went.

## `Reconnects::identify`

Counts an IDENTIFY about to go, or refuses it past [`IDENTIFY_LIMIT`].

## `Reconnects::wait`

How long to wait before connecting again, after a session that was up
for `up`, or never connected, ended with `error`. Waits double until a
session stays up for [`STABLE`], spread so clients don't return
together.

Discord asks for a random wait of one to five seconds after it
ends a session; longer when it keeps ending them.

## `Dispatch`

A dispatched event, its name parsed once as it arrives.

## `Command`

A command for the connection's task.

## `Command::Close`

Close the connection, which ends the session.

## `Gateway`

The gateway session. Its connection runs in a task of its own, which
keeps up the heartbeats and resumes a lost connection, while commands
wait their turn under Discord's send limit.

## `Gateway::events`

Dispatched events, and last, the error that ended the session.

## `Gateway::members_held`

Servers whose members Discord said SelixyYap asked about too often, with
when it may ask again.

Whether Discord asked SelixyYap to wait before asking about `guild_id`'s
members again; requests until then aren't sent.

## `open`

Opens a gateway connection to `url`, as the web client does.

## `Gateway::connect`

Connects and identifies with `presence`, see
[`crate::settings::presence`], returning the gateway and the READY
payload. Refuses with [`TooManyIdentifies`] when `reconnects` has
identified too often.

## `Gateway::connect_at`

Connects as [`Self::connect`] does, to the server at `url`.

## `Gateway::send`

Queues a command, which goes when Discord's send limit allows,
after resuming the session if the connection was lost.

## `Gateway::ended`

The error that ended the session, once its task stopped.

## `Gateway::update_presence`

Tells Discord this session's status and activities.

## `Gateway::update_voice_state`

Join a voice channel, or leave voice with `channel_id` set to `None`.
Sending it again in the same channel only changes the mute and deafen
state others see.

## `Gateway::subscribe`

Subscribes to a server while one of its channels is on screen, as the
web client does. Large servers send their messages only to subscribers.
With `channel`, Discord also sends that channel's member list, its
first [`member_list::ROWS`] rows, as GUILD_MEMBER_LIST_UPDATE.

## `Gateway::create_stream`

Starts sharing to the voice channel this account is in, or with no
server, the DM call. Discord answers with STREAM_CREATE and then
STREAM_SERVER_UPDATE.
