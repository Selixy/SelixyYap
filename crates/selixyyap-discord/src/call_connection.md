# `call_connection.rs`

A call's media connection: this account's microphone out as Opus, and
everyone else's in, decoded per speaker for SelixyYap to mix; and cameras
both ways (`call_video.rs`). It runs on a thread of its own with a small
runtime, as a Go Live stream does, over the same voice connection
(`voice_connection.rs`).

## `BITRATE`

The microphone's bit rate and mode: stereo at 128 kbit/s in Opus's music
mode, as songbird sent it when it ran calls, and as SelixyYap's voice
processing was tuned with.

## `SILENCE`

20 ms of Opus silence, which Discord's clients send five of when they
stop talking.

## `MICROPHONE`

Op 5's flag for a microphone.

## `KEEPALIVE`

How often UDP carries a keepalive, so a quiet connection stays open
through NAT, as songbird, which ran calls before, sent one.

## `START`

A speaker's audio starts playing once this many packets wait: 60 ms.

## `MOST`

At most this many packets wait, 400 ms; beyond, the oldest go, so a
stall never turns into lasting delay.

## `GONE`

A speaker missing this many packets in a row has stopped: 100 ms.

## `QUIET`

A decoded frame quieter than this, in mean square of full scale, can be
skipped unheard: -50 dBFS. The end of a word, such as an "s" or a
vowel dying away, is often quieter than -40 dBFS, and skipping it cut
the word short.

## `SPLICE`

A frame skipped fades into the next over this many samples per channel,
5 ms, so the skip doesn't click.

## `CATCH_UP`

At most this many datagrams waiting in the socket are read before a
tick plays: after a stall, several speakers' audio and a camera's video,
as they came.

## `CATCH_UP_TIME`

And for at most this long, a tenth of a tick, so however much a packet
costs to read, the next tick's microphone isn't held up. What's left is
read between ticks.

## `FORGET`

A speaker heard from no more in this long gives up their decoder.

## `STALLED`

A tick this late means the call stalled rather than woke late: its
schedule starts again from now instead of rushing out what it missed.

## `STILL_DROPPING`

While a speaker's audio is dropped for one reason, it's logged again
after this many more packets: 10 s.

## `MAX_DROPPED`

The most SSRCs whose audio is dropped that a call keeps count of.

## `RETRIES`

Gateway drops in a row that resuming or reconnecting may follow.

## `STEADY`

How long a connection holds before its drop no longer counts with
those before.

## `RESUME_WAIT`

How much longer each resume after the first waits.

## `DIAGNOSE_EVERY`

How often the call's audio is summed up in the log, at debug level.

## `LATE_STEP`

Ticks' lateness is counted in steps of this many microseconds, up to
32 ms; the last step counts any later.

## `SHORT_LOGGED`

Ticks the microphone had no whole frame for are logged once, then every
this many, 5 s of them.

## `Sending`

What the microphone sends: written by SelixyYap, read every 20 ms.

## `Sending::dropped`

Samples dropped from the buffer as too old, counted by its writer.

## `Order`

Orders for a running call.

## `Order::Move`

Connect to another voice server, as for another channel.

## `Order::Film`

Send the camera's frames, or stop.

## `Order::Want`

Ask for these people's cameras, at a quality from 0 to 100 and the
pixels they show at; no others.

## `start`

Starts a call on a thread of its own. The receiver says whether the
first connection succeeded.

## `Ended`

Why the media loop stopped.

## `catches_up`

Whether a tick reads another datagram waiting in the socket, having read
`read` in `taken`.

## `take_frame`

Takes the next 20 ms of the microphone into `pcm`, in both channels,
and says whether a whole frame waited; if not, it takes nothing.

## `closed`

The voice gateway's close code, when it closed with one.

## `codecs`

What a call offers: Opus, H264 for the camera both ways, and VP8 to
receive.

## `Media`

The call's audio and video, kept across moves and reconnections.

## `Media::pcm`

One frame of the microphone, in both channels, and its Opus packet.

## `Media::timestamp`

Goes on 20 ms every tick, sending or not, as a microphone's clock
does. WebRTC's jitter buffer, which plays this account in Discord's
clients, takes a pause the timestamps don't show for packets arriving
that much late, raises its delay to match, and holds back the start of
what comes after the pause.

## `Media::speaking`

Whether op 5 says this account is speaking, and the silent frames
still to send since it stopped.

## `Media::short`

Ticks that sent nothing for lack of a whole frame of the microphone.

## `Media::speakers`

Everyone else, by their audio SSRC, and whose each SSRC is.

## `Media::dropped`

Why each SSRC's audio is being dropped and how many packets have
gone, and whether the microphone was last sent end-to-end encrypted,
as logged.
