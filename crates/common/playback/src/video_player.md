# `video_player.rs`

Plays a video file in the stream worker ([`crate::stream_worker::Job::Play`]),
so FFmpeg reads files people sent outside SelixyYap's window, and its memory
goes when playing stops. The file may still be downloading, in any order
([`crate::playback`]): a read waits for the bytes it needs, and reports
where it waits, so the download can go there.

Three threads share one [`State`]: the decoder fills queues of pictures
and sound, a few hundred milliseconds ahead; the sound thread plays the
sound on PulseAudio, matched to the clock; and the job's own thread shows
each picture when the clock reaches it, takes SelixyYap's controls and reports
back. The clock is the system's, held while there's nothing to play, as
when the download falls behind.

## `RATE`

What the sound plays at: 48 kHz stereo, as SelixyYap's other sound does.

## `QUEUED_PICTURES`

How far ahead the decoder fills its queues.

## `SOUND_AHEAD_MS`

How far ahead the decoder keeps sound while the pictures' queue is full.

## `SOUND_SLACK_MS`

How far sound may stray from the clock before it's skipped or waited for.

## `Download`

A file SelixyYap is still downloading, perhaps out of order: reading reads
only the bytes SelixyYap said arrived, and waits for the rest.

## `Download::at`

Where the next read starts, as the file's own position is.

## `Download::interrupt`

Set when a read should give up: SelixyYap stops or moves elsewhere.

## `Ranges`

Which bytes of a file are there: sorted, separate, half-open ranges.

## `Ranges::add`

Adds the bytes from `from` up to `to`, joining the ranges they touch.

## `Ranges::run`

How many bytes from `at` are there in a row.

## `Ranges::gap`

The first byte from `at` that isn't there, and the next one that is
after it, if any.

## `Progress`

How a download is going, which SelixyYap tells the worker.

## `Arrival::size`

The file's size, once known.

## `Arrival::needed`

The byte a read waits for, and the one last reported, so each wait
is reported once.

## `Progress::needed`

The byte a read waits for, once for each wait.

## `Clock`

The time in the video, which runs while it plays.

## `Sound`

Sound at [`RATE`] in [`CHANNELS`], from `time`; `at` frames of it played.

## `Sound::next_time`

When its next frame plays.

## `Opened`

What the file is, once the decoder opened it.

## `State::generation`

Bumped by each move, so what was queued before it goes.

## `State::sound_frames`

Frames of sound queued.

## `State::ended`

The decoder reached the end of the file.

## `State::seek`

A move the decoder hasn't made yet.

## `State::show_next`

After a move, the next picture shows even while paused.

## `State::size`

The largest pictures are drawn.

## `State::shown`

When the picture showing shows in the file.

## `Playing`

What the job needs besides its file.

## `Playing::size`

The file's size, when SelixyYap knows it before it's downloaded.

## `Playing::width`

Pictures are drawn to fit this.

## `Playing::sound`

Whether to play its sound, on these speakers or the default ones.

## `play`

Plays the video until SelixyYap stops it, reporting what it does.

## `show`

The job's own thread: shows pictures as the clock reaches them and takes
SelixyYap's controls, until it stops.

## `take`

Applies one of SelixyYap's controls.

## `move_to`

Moves to `time_ms`: what's queued goes, and the decoder starts again from
the keyframe before it.

## `decode`

The decoder's thread: opens the file, then keeps the queues filled.

## `play_sound`

The sound thread: plays queued sound when the clock reaches it.

## `Resampler`

Turns sound of any rate and channels into [`RATE`] stereo, by linear
interpolation.

## `Resampler::step`

Input frames for each output frame.

## `Resampler::position`

Where the next output frame falls, in input frames after `last`.

## `Resampler::last`

The previous input's last frame, or none at the start.

## `Resampler::follow`

Takes sound at `rate` with `channels` from now on, as a file's
decoder can change them partway.

## `stereo`

One frame of any channels as stereo: surround's centre goes to both sides.

## `tests::plays_a_video_as_it_downloads`

Plays a fixture as the worker does, the file arriving after a moment.

The last picture comes with the end.

About two seconds, in order, mostly every picture.
