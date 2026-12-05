# `voice_message.rs`

The voice message playing in the conversation view. Its recording, a
small Ogg Opus file, downloads whole, then decodes a packet at a time on
a thread of its own as it plays on the speakers chosen for calls, as
fast and loud as the person chose, from wherever they move it to. At its
end it goes back to the start, kept to play again. One plays at a time;
dropping it stops it and lets its recording go.

## `REPORT_EVERY`

How often the time played goes to the UI as it plays.

## `WINDOW`

The stretch of sound [`Tempo`] moves at once: 30 ms, about a syllable's
pitch period many times over.

## `HOP`

How far apart its windows overlap in what plays: half a window.

## `SEEK`

How far, either way, a window may move to continue the last: 5 ms, the
period of a voice's lowest pitch.

## `PREROLL_MS`

How much before a time a move starts decoding, for the decoder to settle
there: Opus asks for 80 ms.

## `Control`

What the player tells its thread.

## `Control::Play`

Play on from where it is (true), or pause.

## `Control::Move`

Move to this many milliseconds into it, playing or paused as it was.

## `Report`

What the player's download and thread tell it.

## `Report::Loaded`

The recording downloaded and started playing.

## `Report::Position`

It has played this many milliseconds.

## `Report::Moved`

It moved to this many milliseconds, as the player asked: one for each
move, after which its positions count again.

## `Report::Finished`

It played to its end, and waits at the start.

## `Report::Failed`

It stopped, for this reason for the person.

## `Tuning`

How fast and loud it plays, which the person may change as it plays: an
[`f32`] each, by its bits; muted, it plays at no volume.

## `Tuning::speed`

Its speed, kept between half and twice as fast.

## `Tuning::gain`

The gain of its volume slider, squared as the video's is, so its
middle sounds about half as loud.

## `Player::control`

Plays, pauses or moves it; dropping it stops it.

## `Player::moves`

Moves its thread hasn't made yet, whose positions before them are
out of date.

## `Player::start`

Starts downloading `playback`'s recording with `download`, then plays
it from the start on `speakers`, tuned as `tuning` says; or with
`paused_at`, waits there paused.

## `Player::tune`

Plays it as fast and loud as `tuning` says, from its next packet.

## `Player::set_playing`

Plays it on from where it paused, or pauses it.

## `Player::move_to`

Moves it to `at_ms` into the recording, playing or paused as it was.

## `Player::wait`

Waits for news of it. Cancel safe.

## `Player::handle`

Takes news of it. False once it stopped, as when it failed.

## `Speakers`

Where a voice message's sound goes: the speakers, or a test's buffer.

## `Speakers::write`

Queues interleaved stereo samples, waiting while the queue is full.

## `Speakers::latency`

How long until what's written now is heard.

## `play_on`

The player's thread: plays the recording, from the start each time it's
played after its end, or paused where it's moved to then, until the
player is dropped. The speakers are open only while it plays or pauses.

## `play`

Decodes `data` a packet at a time into `speakers`, pausing, playing and
moving as `controls` says, at the speed and volume `tuning` has at each
packet; with `paused_at`, it starts there paused. True once it played to
its end; false when the player was dropped.

## `louder`

Puts stereo frames into `samples` at `gain`, as the speakers take them.

## `Tempo`

Plays interleaved stereo sound faster or slower at the same pitch, as
FFmpeg's `atempo` does, by WSOLA: windows of it, taken a speed's worth of
hops apart, overlap in what plays a hop apart, each moved a little to
where it best continues the one before, so a voice doesn't warble. At
the normal speed each window continues the last exactly, and the sound
comes out as it went in.

## `Tempo::input`

Sound still needed, from where the oldest window may start.

## `Tempo::next`

Where the next window is taken from, around, in `input`.

## `Tempo::follows`

Where the sound after the last window's first half is, which the
next window should sound like.

## `Tempo::tail`

The last window's second half, which the next one's first overlaps.

## `Tempo::window`

A Hann window, whose halves add to 1 when overlapped a hop apart.

## `Tempo::run`

Takes interleaved stereo sound and adds to `output` what plays at
`speed`; returns how many frames of the sound that stands for.

## `Tempo::best`

Where near `around` a window starts that sounds most like the sound at
`follows`, over the hop they overlap, by their correlation. Every
fourth frame of each, in mono, is enough to tell.

## `Tempo::finish`

Adds to `output` what's left at the sound's end: windows over the
last of it, which no whole window reached, with silence after, then
the last window's fading half.

## `tests::Kept`

Speakers that keep what they're given, at once.
