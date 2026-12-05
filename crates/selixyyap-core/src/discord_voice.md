# `discord_voice.rs`

Discord voice: a call over SelixyYap's voice connection with its own audio, from asking
Discord to join until leaving.

## `SENDING_STALE`

How long the call's details show a shared screen's last report: the
worker sends one each second while the stream is live.

## `Share`

Going live: the worker capturing the screen, then the stream Discord
started for it.

## `Share::key`

The stream's key once Discord was asked to start it, so stopping ends
it even before Discord answers.

## `Share::preview`

Uploading the stream's latest preview.

## `Share::start`

Starts the worker; Discord hears of the stream once there's something
to show, so a cancelled dialog shares nothing.

## `Share::show_preview`

Uploads a preview of the stream, in place of one still uploading.
A failed upload is tried again a minute later, as Discord's client
does, up to three times.

## `Share::stop`

Ends the stream on Discord, and the worker with it.

## `next_report`

The next report from the share's worker, or never without a share.

## `Starting`

Asking Discord to start the stream, once frames flow.

## `started`

Discord's answer to going live, or never while it isn't asked.

## `JOIN_SOUND_WAIT`

How long the join sound may wait for the sounds to come.

## `SoundEvent`

What the soundboard's requests came to.

## `SoundEvent::Defaults`

Discord's own sounds.

## `SoundEvent::Favorites`

The account's favourite sounds.

## `SoundEvent::Refused`

Discord didn't play a sound for the others.

## `Joining`

Joining the call: Discord's voice server, then connecting to it.

## `Step`

Where joining a call failed.

## `Step::Asking`

Asking Discord's gateway to join, until it names a voice server.

## `Step::Connecting`

Connecting to that voice server.

## `join_failed`

Logs why joining failed, and gives the error the call ends with, which
the UI shows: the gateway's own sentence, or the voice server's step.

## `kind`

A server's voice channel or a DM's call, for the log.

## `connect`

Connects to the voice server Discord assigned for `channel`.

## `Ringing`

Ringing the others for a DM call this account started: whether Discord
let it ring them.

## `rung`

Whether ringing worked, or never while nothing is being rung.

## `Watch`

Watching someone's stream: Discord's answer, then a worker showing it.

## `Watch::user`

Whose stream it is, by Discord user id.

## `Watch::hear`

Plays the stream's sound, or not, as being deafened changes.

## `Watch::volume`

Plays the stream's sound at the volume chosen for it, times the
speakers'.

## `Watch::open`

Shows the stream from `server`, in place of a worker showing it from
the server it was on before.

## `Watch::stop`

Stops watching on Discord, and the worker with it.

## `watch_event`

Discord's answer, then the worker's reports; never without a watch.

## `call`

A Discord voice call, from asking Discord to join until leaving. Commands
stay responsive throughout, as in a Matrix call.

## `MOVE_TIMEOUT`

How long connecting to the voice server a call moved to may take.

## `open_discord_speakers`

Opens the chosen speakers, or the system default if they're gone.

## `open_discord_microphone`

Opens the chosen microphone, or the system default if it's gone.

## `discord_participants`

Everyone in the Discord voice channel, this account first, with a feed
for each camera on: this account's `own`, and the others' from
`cameras`, which keeps one for each who films.

## `moved_to`

Shows the call in `channel`, where someone moved this account.

## `call_name`

The name of the voice channel or DM call, once Discord said it.

## `alone`

Whether nobody but this account is in a call.
