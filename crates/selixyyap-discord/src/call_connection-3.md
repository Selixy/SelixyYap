# `call_connection.rs` (3)

## `Speaker::decode_next`

Decodes the next packet into `pcm`, or conceals a missing one, and
says how many samples per channel it made.

Dropped, but it held 20 ms of the sender's audio: that's
concealed in its place, as Discord's clients, which play
by timestamp, conceal it, rather than played from the next
packet early, which would leave the cushion short.

Skipped: the one after plays in its place.

Stopped talking: wait for them to start again.

Nothing after it has come either: it's late rather
than lost, so it plays next. Each frame concealed so
makes the queue a frame longer, as far as the packets'
lateness, or the sender's slow clock, needs.

The next packet carries this one's forward error
correction.

## `Speaker::decode`

Decodes packet `sequence`, the first waiting, into `pcm`.

## `Speaker::skips`

Counts what waits after a packet was taken, beyond the 40 ms that
waits once playing starts, and says whether to skip
the frame it decoded to, `samples` long, for the one after.

## `tests::at`

The RTP timestamp of a sender's packet `sequence`, one 20 ms frame a
packet.

## `tests::a_splice_carries_on_from_what_played`

A skipped frame's start carries on from the frame that played before
it, as the decoder made it right after, so the splice starts where
playing left off: even into a frame of the opposite phase, it moves
no faster than the tone itself.

## `tests::talk_without_a_pause`

Plays `seconds` of someone talking without a pause, their packets
sent `ppm` slower than the ticks (faster if negative) and each
arriving up to `jitter` ms late, and returns how many came too late
to play and the most that waited.

## `tests::dropped_packets_play_as_nothing_rather_than_lost`

A sender whose every other packet end-to-end encryption drops, as a
user's log showed for hours, plays a frame a tick, not half speed.

## `tests::a_burst_of_dropped_packets_keeps_the_frames_around_it`

A burst of dropped packets between two frames, as at the start of
people's speech in that log, neither pushes frames out of the queue
nor plays as half a second concealed.

## `tests::dropped_packets_alone_dont_start_a_stopped_speaker`

A sender whose frames all stop decrypting, as when their key for a
new epoch hasn't come, stops after 100 ms and stays silent: the
dropped packets that pile up while it's stopped don't start it again
to conceal frames that never were.

## `tests::through_a_stall`

What a call's thread does through a 300 ms stall on a machine where
reading a packet is slow, `catch_up` deciding how many a tick reads
before it plays: someone talking, a camera's video at 300 packets a
second, and RTCP. Time is counted, not measured: a datagram of
audio takes 100 µs, RTCP 150 and video 300, about fifty times what
opening and parsing one takes here (0.6 to 3 µs, and DAVE about as
much again for audio), as on a slow processor that a game keeps busy. Between ticks it reads a packet at a time, and a due
tick waits for the packet being read, as `select!` does. Returns the
longest a tick's microphone waited, once due, for the tick before to
finish reading (the stall's missed ticks come at once, so each waits
for the last), the audio packets that came too late to play, and the
ticks from the stall on that played nothing for the speaker.

## `tests::two_dropped`

A sender's 48 frames, one packet a tick, with two more packets that
DAVE drops after the 20th: each holding a frame's time of its own if
`own_time`, coming on their own ticks, or else sharing the 20th's
timestamp and coming with it. Returns the ticks that sounded and the
fewest packets that waited to play after a tick once the dropped
ones were passed, two ticks after the second came.

## `tests::dropped_packets_that_held_time_are_concealed_in_place`

Dropped packets each a frame later than the last, as from a sender
some of whose frames don't decrypt, held 20 ms of their audio:
concealed in their place, they keep the sender's timing, and the
40 ms cushion that waits for late packets. Played from the next
packet instead, the frames after came 40 ms early, and nothing was
left waiting for a late one.

## `tests::dropped_packets_sharing_a_timestamp_play_as_nothing`

Dropped packets that share a timestamp held no time of their own,
as in the log #176 fixed: they play as nothing, and the frames
around them keep the cushion.
