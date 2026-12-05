# `voice_join.rs`

Joining a voice channel: the join waits for Discord to say both the
voice session and the voice server, or gives up after a while.

## `VoiceJoin`

The voice join under way, if any.

## `Pending::answers`

Whether a voice state or voice server event is about this join: in
its server, or for a DM call, its channel, as those carry no server.

## `VoiceJoin::start`

Waits for the server of a join just asked for, replacing any other.

## `VoiceJoin::leave`

Stops waiting for a join in `guild`, which this account left;
returns whether one was under way.

## `VoiceJoin::awaits`

Whether a voice server update is the one this join waits for, rather
than one moving a call under way.

## `VoiceJoin::apply`

Takes in a dispatch, and answers the join once Discord said all it
needs. Only a voice state of this gateway session answers it, not
one of this account's other clients.

## `VoiceJoin::timed_out`

Gives up on the join once Discord took too long to assign a server.
