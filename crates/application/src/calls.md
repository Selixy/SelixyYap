# `calls.rs`

Joining and switching calls, and answering them, and the sounds they make.

## `call_sounds`

The sound a change in the call makes: this account joining or leaving it,
or, while it's there, someone else connecting or going, or starting or
stopping a stream. People arriving together make one sound. Reconnecting makes none,
and nor do those a DM call is still ringing, until they answer.

## `stream_sound`

Someone else already in the call going live, or ending their stream.
Those streaming as this account arrives, or as they arrive, make only the
sound of joining, and those leaving mid-stream the sound of leaving, which
come first.

## `viewer_sound`

Someone else starting or stopping watching this account's stream, or the
one it watches, while that stream goes on.

## `Application::request_video_call`

Joins a room's call and, once it is connected, turns the camera on,
as Discord's video call button does; in a call already, only the
camera goes on.

## `Application::film_when_connected`

Turns the camera on for the call [`AppState::pending_camera`] waits
for, once it connects.

## `Application::show_voice_person`

Someone in a voice channel's list was clicked: shows the channel,
and watches them if they share their screen. Watching from outside
the call joins it once asked, as [`AppState::switch_voice`] does, and
[`Self::watch_when_connected`] then watches.

## `Application::watch_when_connected`

Watches the stream [`AppState::pending_watch`] waits for, once its
call is connected and they show sharing in it.

## `Application::voice_command`

A call command, with the sound of muting or deafening in a call.
