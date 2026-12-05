# `discord_audio.rs`

Discord voice's audio on this machine. LiveKit's device module only serves
its own calls, so Discord voice opens the chosen microphone and speakers
itself, through [`crate::audio_io`]. The microphone goes through WebRTC's
echo cancellation, DeepFilterNet's noise suppression (or RNNoise's), WebRTC's
gain control, SelixyYap's leveling and the microphone's volume, and a gate
that speech opens.

## `AVAILABLE`

Whether Discord voice has audio on this platform yet.

## `SPEAKING_HOLD`

Someone counts as speaking for this long after their last loud frame.

## `SPEAKING_FLOOR`

Frames quieter than this, in RMS dBFS, don't count as speech.

## `Hearing`

Hears a Discord call: mixes everyone into the speakers, with the
soundboard's sounds, and notes who spoke.

## `Playing`

A soundboard sound playing: 48 kHz interleaved stereo, how far it has
played, and its own volume.

## `SOUNDS_AT_ONCE`

Sounds playing at once at most; another stops the oldest.

## `Hearing::set_deafened`

Deafening stops the sounds playing, as in Discord.

## `Hearing::play`

Plays a soundboard sound, 48 kHz interleaved stereo, at its own
`volume` times the speakers'; not while deafened.

## `Hearing::speaking`

The Discord users heard speaking just now.

## `Hearing::on_call_thread`

The call's thread decodes and mixes everyone each 20 ms; held up,
the speakers run dry.

## `FRAME_SAMPLES`

Samples in one 20 ms frame of the call, interleaved stereo.

## `SPARE`

Frames the speakers played come back here to be mixed into again, so a
call doesn't allocate one every 20 ms. The queues they pass through bound
how many there are.

## `SPARE_MOST`

More than the queues hold, so none is dropped in a call.

## `mix`

Sums everyone's 20 ms of interleaved stereo into `out`, each at the volume
chosen for them, and the next 20 ms of each sound at its own volume times
the `speakers'`, clipping at full scale. Sounds that ended go.

## `decibels`

RMS level in dBFS.

## `NOT_SPEECH`

The gate opens on a block the suppressor takes for speech that's louder
than the sensitivity, in RMS dBFS after processing, or on any block this
many dB louder still, once [`OPEN_AFTER`] such blocks come in a row.

## `OPEN_AFTER`

What's left of a click comes out of DeepFilterNet louder than the
sensitivity, over two blocks since its frames overlap, and its speech
estimate takes it for speech: one such block opened the gate on 7 of 33
mouse clicks, two on 4. While open, one block holds it.

## `GATE_HOLD`

It stays open this many 10 ms blocks after the last that would open it.

## `BEFORE_OPENING`

Blocks kept from before the gate opens and sent when it does: a word's
quiet start, such as an "h", comes before it's loud or clear enough to open
it. Speech goes out this much later while the gate stays open.

## `WARM_UP`

The suppressor takes a few blocks to learn the noise, which passes
meanwhile, so the gate stays shut for this many after the microphone opens.

## `Gate`

Sends the microphone only while someone talks, starting a little before.

## `Gate::sensitivity`

The quietest speech it opens on, in RMS dBFS.

## `Gate::opening`

How many blocks in a row would have opened it.

## `Gate::before`

The last blocks while shut, oldest first.

## `Gate::sent`

What the last block sends.

## `Gate::block`

Takes the next 10 ms block, with its level and whether the suppressor
takes it for speech, and returns the blocks to send: none while closed,
and on opening, those kept from before too.

## `Gate::pass`

Takes the next block in push-to-talk, which sends it while `open`
rather than when it hears speech, as Discord's does.

## `Reverse`

The playback side's copy of what it played, for echo cancellation.

## `Speakers`

Plays the call through the chosen speakers until dropped.

## `MicrophoneThread`

The thread that runs a call's microphone, one [`capture`] after another.
Between them, while muted, it waits with the noise suppressor, which
isn't Send, so that unmuting or switching microphones doesn't load
DeepFilterNet again, 0.2 s of a core. It keeps the suppressor's 39 MiB
until the call drops it, which ends the thread.

## `CaptureRequest`

What a capture needs, sent to the microphone thread.

## `MicrophoneThread::start`

Hands `request` to the thread, starting it if it isn't running.

## `Capture`

Sends the processed microphone to the call until dropped.

## `Capture::talking`

Whether the voice gate is open: the microphone hears speech.

## `GateMeter`

The Discord microphone's level as the voice gate hears it, after all the
processing, and whether the gate would be open: for setting the
sensitivity. It opens the microphone itself and sends nothing, so it works
outside calls and beside one. Can also play the processed input locally
to test the microphone, before the voice gate. Stops when dropped.

## `MeterShared::level`

RMS dBFS, as f32 bits, held a moment so speech reads steadily.

## `MeterShared::silent_blocks`

How many blocks in a row the microphone gave nothing at all.

## `GateMeter::start`

Starts measuring `microphone`, a device id from
[`crate::voice::State`], or the system default for `None`.
With `listen`, plays it through `speaker` (or the default) as
well, after the processing and before the gate. Tests
(`test-fixtures`) open no device: it reads silence.

## `GateMeter::level`

In RMS dBFS; minus infinity before the first block.
