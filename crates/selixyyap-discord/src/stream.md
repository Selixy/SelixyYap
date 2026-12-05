# `stream.rs`

Go Live signalling. A stream is named by its key, and Discord serves it
from a voice server of its own: going live or watching sends a gateway op,
and Discord answers STREAM_CREATE, naming the RTC server, then
STREAM_SERVER_UPDATE with the endpoint and token to connect with. The
stream connection reuses the voice session id of the call it belongs to.

## `key`

The key of `user`'s stream: in a server's voice channel, or with
[`PRIVATE`] for the server, in a DM or group DM call.

## `parse`

The server, channel and streamer a stream's key names; the server of a
DM call's stream is [`PRIVATE`].

## `StreamServer`

What the stream connection needs, like [`crate::service::VoiceServer`]
for a call.

## `StreamServer::rtc_server_id`

The server id the stream connection identifies with, in place of a
call's guild id.

## `Opening`

A stream started or watched, until Discord has said where it's served.

## `Opening::apply`

Takes in a dispatch about the stream `key`.

## `Opening::server`

The finished details, once both answers are in.
