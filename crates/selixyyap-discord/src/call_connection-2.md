# `call_connection.rs` (2)

## `Media::filming`

This account's camera, while it films, and everyone else's.

## `Media::stats`

How the connection is doing, for SelixyYap to show, and what Discord's
last receiver reports said about this account's packets.

## `Diagnostics`

What a call's audio did over [`DIAGNOSE_EVERY`], for one line in the
log at debug level: counts the ticks add to, with no logging of their
own.

## `Diagnostics::mic_frames`

Ticks that played the microphone, and of those, the ones with less
than a frame of it waiting and with none, which send nothing.

## `Diagnostics::mic_fewest`

The fewest samples of the microphone that waited as a tick took a
frame, and those its buffer dropped as too old.

## `Diagnostics::late`

Ticks by how late they came, in [`LATE_STEP`]s, and the latest.

## `Diagnostics::batch_most`

The most datagrams a tick read before playing, and the longest that
reading took.

## `Diagnostics::dave_dropped`

Audio packets DAVE dropped.

## `Diagnostics::microphone`

A tick that played the microphone, with `waiting` samples of it.

## `Diagnostics::late_p99`

How late 99 ticks in 100 came at most, to a step.

## `Diagnostics::log`

Logs what was counted since the last time, with what the speakers
counted, and starts again.

## `Media::reset`

A new connection: speakers, cameras and their SSRCs start over.

## `Media::wait_for_move`

Waits, with no connection, for the call to move to another voice
server, for [`MOVE_GRACE`]; orders meanwhile apply once it's there.
Without a move it has ended.

## `Media::secure`

Notes whether frames leave end-to-end encrypted, and the group's
privacy code.

## `Media::learn`

Learns whose audio each SSRC carries from their speaking messages
and their video ones. Someone already talking when SelixyYap joins may
send no speaking message again; their video message, sent for
everyone in the call, names their audio too.

## `Media::report_drop`

Logs why a speaker's audio is dropped when the reason changes, and
every 10 s while it lasts, since it otherwise vanishes unheard. The
first dropped frame's size and Opus TOC byte tell silence from speech.

## `Media::send`

Sends 20 ms of the microphone while it plays, then five silent
frames when it stops. Each call is a tick. A tick with less than a
whole frame of the microphone waiting, as when its thread is held
up, sends nothing: others' clients conceal the missing packet, which
sounds smoother than a frame cut short with silence, and what waited
goes in the next one.

## `Media::receive`

Queues a received Opus packet for its speaker, hands a camera's
packet on, and reads RTCP about this account's packets: their loss,
and what the camera's viewers ask of it.

## `Media::hear`

Plays everyone's next 20 ms, and forgets those long gone.

## `Speaker`

One speaker's audio on its way to the mix: packets in order, waiting a
little for those that come late, and decoded one 20 ms frame a tick.

## `Speaker::waiting`

Packets by sequence number, oldest first, with their RTP timestamps.
An empty one is a packet end-to-end encryption dropped, which plays as
nothing, unless it held 20 ms of its own.

## `Speaker::next`

The sequence number to play next, while playing.

The next 20 ms, or nothing while waiting to start or once stopped.

## `Speaker::follows`

The RTP timestamp that follows what played last: a dropped packet
with it, before a packet to play with a later one, held that much of
the sender's audio.

## `Speaker::missing`

Packets missing in a row.

## `Speaker::skipped`

Frames skipped for the one after, and concealed, for the log.

## `Speaker::surplus`

Whether the packets wait longer than their lateness needs, as a
sender whose clock runs fast makes them.

## `Speaker::pcm`

The last packet decoded, interleaved stereo: room for the longest an
Opus packet can be, 120 ms. Voice comes in 20 ms packets, but music
bots that pass a source's Opus through can send 40 or 60 ms ones.

## `Speaker::left`

What of `pcm` is still to play, 20 ms a tick.

## `LONGEST`

The most samples per channel an Opus packet decodes to: 120 ms.

## `CHANNELS`

Interleaved channels of received audio.

## `splice`

Fades the start of a skipped frame, which carries on from what played
before it, into the start of the frame that plays instead.

## `before`

Whether sequence number `a` comes before `b`, across wrapping.

## `Speaker::skip`

Notes that packet `sequence` came but has nothing to play, so it
isn't concealed as lost: senders' packets that end-to-end encryption
drops, which can come many to a frame.

## `Speaker::insert`

A packet with something to play takes a skipped one's place.

Skipped packets don't count, as they hold nothing to wait for,
but a run of them is bounded too. A stopped speaker stays
stopped: dropped packets piling up mustn't start it.

## `Speaker::queued`

The packets waiting with something to play.

## `Speaker::held_time`

Whether a dropped packet with `timestamp` held 20 ms of the sender's
audio: it follows what played, and the next packet to play comes
after it. Dropped packets that share a timestamp with a packet to
play, or come in the same 20 ms as many do, held none.
